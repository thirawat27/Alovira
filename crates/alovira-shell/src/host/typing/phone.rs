//! The view of Android that the keyboard writes into.
//!
//! The library that winit stands on opens a window that gets keys, and no text. So `Typing.java` adds a view to that
//! window. It comes with the library as `typing.dex`, and is loaded when the first window opens, so that nobody has
//! to build anything of Java.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use alovira_core::input::{Event, Key};
#[cfg(feature = "android-screen-reader")]
use jni::Env;
use jni::errors::Result;
#[cfg(feature = "android-screen-reader")]
use jni::objects::JObject;
use jni::objects::{JClass, JString};
use jni::refs::Global;
use jni::{JValue, JavaVM, jni_sig, jni_str};
use winit::window::Window;

use super::byte_at;
use super::mirror::{Look, Mirror};

/// What `Typing.java` is after it was built.
const CODE: &[u8] = include_bytes!("typing.dex");

/// The view that takes text for the program.
pub struct Typing {
    window: Arc<Window>,
    class: Arc<Global<JClass<'static>>>,
    news: Receiver<String>,
    mirror: Mirror,
    round: i32,
    open: bool,
    /// The view could not be added, so the window takes keys as before.
    broken: bool,
}

/// Loads the class, unless this Android is too old for it.
fn load(vm: &JavaVM) -> Result<Option<Global<JClass<'static>>>> {
    vm.attach_current_thread(|env| {
        let code = env.byte_array_from_slice(CODE)?;
        let buffer = env
            .call_static_method(
                jni_str!("java/nio/ByteBuffer"),
                jni_str!("wrap"),
                jni_sig!("([B)Ljava/nio/ByteBuffer;"),
                &[JValue::Object(&code)],
            )?
            .l()?;
        let parent = env
            .call_static_method(
                jni_str!("java/lang/ClassLoader"),
                jni_str!("getSystemClassLoader"),
                jni_sig!("()Ljava/lang/ClassLoader;"),
                &[],
            )?
            .l()?;
        let loader = env.new_object(
            jni_str!("dalvik/system/InMemoryDexClassLoader"),
            jni_sig!("(Ljava/nio/ByteBuffer;Ljava/lang/ClassLoader;)V"),
            &[JValue::Object(&buffer), JValue::Object(&parent)],
        )?;
        let name = env.new_string("alovira.Typing")?;
        let class = env
            .call_method(
                &loader,
                jni_str!("loadClass"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
                &[JValue::Object(&name)],
            )?
            .l()?;
        let class = env.cast_local::<JClass>(class)?;
        let fits = env.call_static_method(&class, jni_str!("fits"), jni_sig!("()Z"), &[])?.z()?;
        if fits { env.new_global_ref(&class).map(Some) } else { Ok(None) }
    })
}

/// Waits until the keyboard did something.
fn next(vm: &JavaVM, class: &Global<JClass<'static>>) -> Result<String> {
    vm.attach_current_thread(|env| {
        let sig = jni_sig!("()Ljava/lang/String;");
        let text = env.call_static_method(class, jni_str!("take"), sig, &[])?.l()?;
        env.cast_local::<JString>(text)?.try_to_string(env)
    })
}

/// Reads how the text looks from `start;end;caret;text`, in units of UTF-16.
fn look(told: &str) -> Option<Look> {
    let mut parts = told.splitn(4, ';');
    let mut place = || parts.next()?.parse::<i32>().ok();
    let (start, end, caret) = (place()?, place()?, place()?);
    let text = parts.next()?;
    // Below zero is nowhere.
    let at = |i: i32| byte_at(text, usize::try_from(i).unwrap_or(0));
    Some(Look { composing: at(start)..at(end), caret: at(caret), text: text.into() })
}

impl Typing {
    /// Gets everything ready, or tells why the window only takes keys. `wake` is called when there is something new.
    pub fn new(window: Arc<Window>, wake: impl Fn() + Send + 'static) -> Option<Self> {
        let complain =
            |e: jni::errors::Error| eprintln!("alovira: the keyboard only sends keys: {e}");
        // It is there when winit has the same version of this library.
        let vm = JavaVM::singleton().map_err(complain).ok()?;
        let class = Arc::new(load(&vm).map_err(complain).ok()??);
        let (tell, news) = channel();
        let of_thread = class.clone();
        std::thread::Builder::new()
            .name("alovira keyboard".into())
            .spawn(move || {
                while let Ok(text) = next(&vm, &of_thread) {
                    if tell.send(text).is_err() {
                        break;
                    }
                    wake();
                }
            })
            .ok()?;
        let mirror = Mirror::default();
        let new = Self { window, class, news, mirror, round: 0, open: false, broken: false };
        new.call(jni_str!("start"), None);
        Some(new)
    }
}

impl Typing {
    /// Runs `work` with the view that fills the window of the program, while there is one.
    #[cfg(feature = "android-screen-reader")]
    pub fn with_view(&self, work: impl FnOnce(&mut Env, JObject) -> Result<()>) -> Result<()> {
        JavaVM::singleton()?.attach_current_thread(|env| {
            let sig = jni_sig!("()Landroid/view/View;");
            let view = env.call_static_method(&**self.class, jni_str!("window"), sig, &[])?.l()?;
            if view.is_null() { Ok(()) } else { work(env, view) }
        })
    }

    fn call(&self, name: &jni::strings::JNIStr, round: Option<i32>) {
        let done = JavaVM::singleton().and_then(|vm| {
            vm.attach_current_thread(|env| {
                match round {
                    Some(r) => {
                        let args = [JValue::Int(r)];
                        env.call_static_method(&**self.class, name, jni_sig!("(I)V"), &args)?
                    }
                    None => env.call_static_method(&**self.class, name, jni_sig!("()V"), &[])?,
                };
                Ok(())
            })
        });
        if let Err(e) = done {
            eprintln!("alovira: the keyboard does not listen: {e}");
        }
    }

    /// Shows the keyboard while the program has a caret, and hides it after.
    pub fn allow(&mut self, on: bool) {
        if self.broken {
            return self.window.set_ime_allowed(on);
        }
        if on {
            if !self.open {
                self.round += 1;
                self.mirror = Mirror::default();
            }
            self.call(jni_str!("show"), Some(self.round));
        } else if self.open {
            self.call(jni_str!("hide"), None);
        }
        self.open = on;
    }

    /// The program goes on elsewhere, and what is being composed stays where it is.
    pub fn settle(&mut self) -> Vec<Event> {
        if !self.open || self.broken || self.mirror.is_empty() {
            return Vec::new();
        }
        self.round += 1;
        self.call(jni_str!("restart"), Some(self.round));
        self.mirror.settle()
    }

    /// What was written since the last time.
    pub fn take(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        while let Ok(told) = self.news.try_recv() {
            self.read(&told, &mut out);
        }
        out
    }

    fn read(&mut self, told: &str, out: &mut Vec<Event>) {
        if told == "F" {
            eprintln!("alovira: the keyboard only sends keys: there is no window for its view");
            self.broken = true;
            return self.window.set_ime_allowed(self.open);
        }
        if let Some(sides) = told.strip_prefix("I;") {
            let sides: Vec<_> = sides.split(';').flat_map(str::parse).collect();
            return sides.try_into().map_or((), crate::android::set_covered);
        }
        let mut parts = told.splitn(3, ';');
        let (kind, round, rest) = (parts.next(), parts.next(), parts.next().unwrap_or_default());
        if !self.open || round.and_then(|r| r.parse().ok()) != Some(self.round) {
            return;
        }
        match (kind, rest) {
            (Some("T"), _) => {
                out.extend(look(rest).iter().flat_map(|l| self.mirror.follow(l)));
            }
            // The keyboard forgot the text.
            (Some("N"), _) => out.append(&mut self.mirror.settle()),
            (Some("K"), "Enter") => {
                out.append(&mut self.mirror.settle());
                out.push(Event::Key(Key::Enter));
            }
            (Some("K"), "Backspace") => out.push(Event::Key(Key::Backspace)),
            _ => {}
        }
    }
}
