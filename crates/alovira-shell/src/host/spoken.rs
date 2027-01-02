//! What the screen reader of Android finds in the window.
//!
//! winit opens a window without views, so there is nothing to find. This hangs the widgets on the view that fills the
//! window, which the system asks for what is in it.

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
use accesskit_android::InjectingAdapter;
use jni::errors::Result;
use jni::objects::JObject;
use jni::refs::Global;
use jni::{Env, jni_sig, jni_str};
use nexaccess_winit::{Event, WindowEvent};

use super::typing::Typing;

/// Hands what the screen reader wants to the thread of the program.
struct Teller<F>(F);

impl<F: Fn(WindowEvent)> ActivationHandler for Teller<F> {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        // The next frame has it.
        (self.0)(WindowEvent::InitialTreeRequested);
        None
    }
}

impl<F: Fn(WindowEvent)> ActionHandler for Teller<F> {
    fn do_action(&mut self, r: ActionRequest) {
        (self.0)(WindowEvent::ActionRequested(r));
    }
}

/// The widgets of a window, for the screen reader.
pub struct Spoken {
    adapter: InjectingAdapter,
    view: Global<JObject<'static>>,
}

impl Spoken {
    /// Hangs the widgets on the view of the window, which is a new one when the system made the window anew.
    pub fn follow(
        old: &mut Option<Self>,
        typing: &Typing,
        window: winit::window::WindowId,
        tell: impl Fn(Event) + Clone + Send + 'static,
    ) {
        let tell = move |window_event| tell(Event { window_id: window, window_event });
        let done = typing.with_view(|env, view| {
            if let Some(o) = old
                && env.is_same_object(&o.view, &view)?
            {
                return Ok(());
            }
            *old = None;
            if !is_taken(env, &view)? {
                let (asked, acts) = (Teller(tell.clone()), Teller(tell));
                let adapter = InjectingAdapter::new(env, &view, asked, acts);
                *old = Some(Self { adapter, view: env.new_global_ref(&view)? });
            }
            Ok(())
        });
        if let Err(e) = done {
            eprintln!("alovira: screen readers do not see the program: {e}");
        }
    }

    /// Tells what there is now, if a screen reader asked for it.
    pub fn tell(&mut self, tree: impl FnOnce() -> TreeUpdate) {
        self.adapter.update_if_active(tree);
    }
}

/// Whether something else speaks for the view already. The adapter would end the program then.
fn is_taken(env: &mut Env, view: &JObject) -> Result<bool> {
    let sig = jni_sig!("()Landroid/view/View$AccessibilityDelegate;");
    let other = env.call_method(view, jni_str!("getAccessibilityDelegate"), sig, &[])?.l()?;
    Ok(!other.is_null())
}
