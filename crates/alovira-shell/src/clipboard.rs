//! The clipboard, which every kind of system keeps in its own way.

#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
mod system {
    /// The clipboard of the desktop, opened when it is first needed.
    #[derive(Default)]
    pub struct Clipboard(Option<arboard::Clipboard>);

    impl Clipboard {
        fn open(&mut self) -> Option<&mut arboard::Clipboard> {
            if self.0.is_none() {
                self.0 = arboard::Clipboard::new().ok();
            }
            self.0.as_mut()
        }

        pub fn copy(&mut self, text: String) {
            if let Some(c) = self.open() {
                // Another program may hold the clipboard. There is nobody to tell.
                _ = c.set_text(text);
            }
        }

        pub fn text(&mut self) -> Option<String> {
            self.open()?.get_text().ok()
        }
    }
}

#[cfg(target_os = "ios")]
mod system {
    /// The clipboard of the system, which needs no connection.
    #[derive(Default)]
    pub struct Clipboard(());

    #[expect(clippy::unused_self, reason = "the others have something to keep")]
    impl Clipboard {
        pub fn copy(&mut self, text: String) {
            crate::ios::copy(&text);
        }

        pub fn text(&mut self) -> Option<String> {
            crate::ios::copied()
        }
    }
}

#[cfg(target_os = "android")]
mod system {
    /// Keeps what was copied inside of the program, where nothing reaches the clipboard of the
    /// system yet.
    #[derive(Default)]
    pub struct Clipboard(Option<String>);

    impl Clipboard {
        pub fn copy(&mut self, text: String) {
            self.0 = Some(text);
        }

        pub fn text(&mut self) -> Option<String> {
            self.0.clone()
        }
    }
}

#[cfg(target_family = "wasm")]
mod system {
    use wasm_bindgen_futures::{JsFuture, spawn_local};

    /// The clipboard of the browser. What was copied is also kept here, for a page that may not read or
    /// write the one of the browser.
    #[derive(Default)]
    pub struct Clipboard(Option<String>);

    /// Pages that did not come over a safe connection have none.
    fn of_browser() -> Option<web_sys::Clipboard> {
        let window = web_sys::window().filter(web_sys::Window::is_secure_context)?;
        Some(window.navigator().clipboard())
    }

    impl Clipboard {
        pub fn copy(&mut self, text: String) {
            if let Some(c) = of_browser() {
                let written = JsFuture::from(c.write_text(&text));
                spawn_local(async move { _ = written.await });
            }
            self.0 = Some(text);
        }

        /// What this program copied. A host of its own cannot wait for the browser.
        #[cfg(feature = "unstable")]
        pub fn text(&mut self) -> Option<String> {
            self.0.clone()
        }

        /// Asks the browser for the text, which may ask the user. `tell` gets it later.
        pub fn ask(&self, tell: impl FnOnce(String) + 'static) {
            let own = self.0.clone();
            let asked = of_browser().map(|c| JsFuture::from(c.read_text()));
            spawn_local(async move {
                let text = match asked {
                    Some(asked) => asked.await.ok().and_then(|t| t.as_string()),
                    None => None,
                };
                if let Some(text) = text.or(own) {
                    tell(text);
                }
            });
        }
    }
}

pub use system::Clipboard;
