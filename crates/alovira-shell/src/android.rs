//! How Android starts a program: not with `main`, but with a library that it loads.

use std::fmt::Display;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use winit::event_loop::EventLoopBuilder;
use winit::platform::android::EventLoopBuilderExtAndroid;
pub use winit::platform::android::activity::AndroidApp;

use crate::{Error, ErrorKind};

/// What the system gave the program.
static APP: Mutex<Option<AndroidApp>> = Mutex::new(None);

/// What the system said covers the window at the left, the top, the right and the bottom, in pixels.
static COVERED: Mutex<[i32; 4]> = Mutex::new([0; 4]);

/// Runs `main` with what the system gave, and ends the program after it.
pub fn start<E: Display>(app: AndroidApp, main: impl FnOnce() -> Result<(), E>) {
    *APP.lock().unwrap_or_else(PoisonError::into_inner) = Some(app);
    let failed = main().err();
    if let Some(e) = &failed {
        // It goes to the log of the system.
        eprintln!("alovira: {e}");
    }
    // The system would keep the process for the next start, in which winit opens no second window.
    std::process::exit(failed.is_some().into());
}

/// Connects the window with the system.
pub(crate) fn connect<T>(events: &mut EventLoopBuilder<T>) -> Result<(), Error> {
    let app = APP.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let app = app.ok_or_else(|| {
        let text = "on Android a program starts with `alovira::android_main!`";
        Error::new(ErrorKind::WindowSystem, text)
    })?;
    events.with_android_app(app);
    Ok(())
}

/// Whether the phone shows programs dark, if it tells.
pub(crate) fn is_dark() -> Option<bool> {
    use winit::platform::android::activity::ndk::configuration::UiModeNight;
    let app = APP.lock().unwrap_or_else(PoisonError::into_inner);
    match app.as_ref()?.config().ui_mode_night() {
        UiModeNight::Yes => Some(true),
        UiModeNight::No => Some(false),
        _ => None,
    }
}

/// The folder in which only this program reads and writes.
pub(crate) fn folder() -> Option<std::path::PathBuf> {
    APP.lock().unwrap_or_else(PoisonError::into_inner).as_ref()?.internal_data_path()
}

/// Keeps what covers the window at the left, the top, the right and the bottom, in pixels.
pub(crate) fn set_covered(sides: [i32; 4]) {
    *COVERED.lock().unwrap_or_else(PoisonError::into_inner) = sides;
}

/// What covers the window at the left, the top, the right and the bottom, in pixels.
pub(crate) fn covered() -> [i32; 4] {
    *COVERED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Notices that the system waits for the program to end while its window is gone. It does so when it
/// starts the program anew, for example after the user chose other colors, and winit does not tell.
/// The phone would say that the program does not respond.
pub(crate) struct Watch {
    app: AndroidApp,
    /// What the main thread was asked, which is stuck when it does not answer.
    asked: Option<Receiver<()>>,
    looked: Instant,
    /// How many looks found no answer. They are counted, because the phone may freeze the program for a
    /// long time between two of them.
    silent: u32,
}

impl Watch {
    /// How often it looks.
    const EVERY: Duration = Duration::from_secs(1);

    pub fn new() -> Option<Self> {
        let app = APP.lock().unwrap_or_else(PoisonError::into_inner).clone()?;
        Some(Self { app, asked: None, looked: Instant::now(), silent: 0 })
    }

    /// When to look the next time, or `None` if the program has to end.
    pub fn look(&mut self, now: Instant) -> Option<Instant> {
        if now >= self.looked + Self::EVERY {
            self.looked = now;
            self.silent += 1;
            if self.asked.as_ref().is_none_or(|a| a.try_recv().is_ok()) {
                let (tell, asked) = channel();
                self.app.run_on_java_main_thread(Box::new(move || _ = tell.send(())));
                (self.asked, self.silent) = (Some(asked), 0);
            }
        }
        (self.silent < 3).then_some(self.looked + Self::EVERY)
    }
}
