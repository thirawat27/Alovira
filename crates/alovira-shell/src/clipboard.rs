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

#[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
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

pub use system::Clipboard;
