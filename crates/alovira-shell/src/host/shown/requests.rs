//! Carries out what the program and the user ask of the window.

use alovira_core::context::Command;
use alovira_core::input::Event;
use winit::dpi::{LogicalSize, PhysicalPosition};
#[cfg(feature = "tray")]
use winit::event::WindowEvent;
use winit::window::{Fullscreen, UserAttentionType};

#[cfg(any(
    feature = "dialogs",
    target_family = "wasm",
    all(feature = "drag-files", any(windows, target_os = "macos"))
))]
use super::super::Message;
use super::super::window::level;
use super::{Common, Shown};
use crate::Program;
use crate::events::open_url;

/// Shows a message of the system. That may take a moment, so it happens on another thread.
#[cfg(all(
    feature = "notifications",
    not(any(target_os = "android", target_os = "ios", target_family = "wasm"))
))]
fn notify(id: Option<String>, title: String, body: String) {
    std::thread::spawn(move || {
        let mut new = notify_rust::Notification::new();
        new.summary(&title).body(&body);
        #[cfg(windows)]
        if let Some(id) = &id {
            new.app_id(id);
        }
        #[cfg(not(windows))]
        if let Some(id) = &id {
            new.appname(id);
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        if notify_rust::get_capabilities().is_ok_and(|c| c.iter().any(|c| c == "body-markup")) {
            new.body(&without_marks(&body));
        }
        // Where the user turned messages off there is nobody to tell.
        _ = new.show();
    });
}

/// Phones and browsers have messages of their own kind, which this cannot reach yet.
#[cfg(all(
    feature = "notifications",
    any(target_os = "android", target_os = "ios", target_family = "wasm")
))]
fn notify(_: Option<String>, _: String, _: String) {}

/// Text for systems that read some marks of HTML in a message. A message has none, and would lose
/// what looks like one, or show a link that came from elsewhere.
#[cfg(any(
    test,
    all(
        feature = "notifications",
        unix,
        not(any(target_os = "macos", target_os = "android", target_os = "ios"))
    )
))]
fn without_marks(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

impl Shown {
    pub(super) fn command(&mut self, c: &mut Common<impl Program>, command: Command) {
        let Some(open) = &mut self.open else { return };
        match command {
            Command::Copy(text) => c.clipboard.copy(text),
            #[cfg(feature = "clipboard-images")]
            Command::CopyImage(image) => c.clipboard.copy_image(&image),
            Command::Paste => self.paste(c),
            Command::OpenUrl(url) => open_url(&url),
            Command::Close => self.closing = true,
            Command::HideWindow => open.window.set_visible(false),
            Command::ShowWindow => self.come_forward(),
            Command::DragWindow => {
                if open.window.drag_window().is_ok() {
                    // The system keeps the end of the drag to itself.
                    self.push(Event::PointerUp);
                }
            }
            Command::Minimize => open.window.set_minimized(true),
            Command::ToggleMaximized => {
                open.window.set_maximized(!open.window.is_maximized());
            }
            Command::FullScreen(on) => {
                open.window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
            }
            Command::RequestAttention => {
                let kind = Some(UserAttentionType::Informational);
                open.window.request_user_attention(kind);
            }
            Command::SetSize(size) if size.is_finite() && size.x >= 1.0 && size.y >= 1.0 => {
                let size = size * self.ctx.zoom();
                // Where the system decides, it stays as it is.
                _ = open.window.request_inner_size(LogicalSize::new(size.x, size.y));
            }
            Command::SetPosition(x, y) => {
                open.window.set_outer_position(PhysicalPosition::new(x, y));
            }
            Command::HideFromCapture(on) => open.window.set_content_protected(on),
            Command::KeepOnTop(on) => open.window.set_window_level(level(on)),
            Command::ClickThrough(on) => {
                // Systems without this leave the window as it is.
                _ = open.window.set_cursor_hittest(!on);
                // Otherwise the next look at the gaps would take the pointer back.
                (open.through, open.in_gap) = (on, false);
            }
            Command::SetTitle(title) => {
                open.window.set_title(&title);
                #[cfg(target_family = "wasm")]
                super::super::page::set_title(&open.window, &title);
                self.options.title = title;
            }
            Command::UploadImage { .. } | Command::RemoveImage(_) => c.images.push(command),
            #[cfg(feature = "dialogs")]
            Command::ChooseFiles(d) => {
                self.choose_files(c, d);
            }
            #[cfg(all(feature = "drag-files", any(windows, target_os = "macos")))]
            Command::DragFiles(files) => {
                // Windows comes back from it after the drop, and the frame should not take as long.
                let message = Message::Drag(open.window.id(), files);
                // It can only fail when the program is ending anyway.
                _ = c.proxy.send_event(message);
            }
            #[cfg(feature = "notifications")]
            Command::Notify { title, body } => notify(self.options.id.clone(), title, body),
            Command::OpenWindow(_) | Command::CloseWindow(_) => c.asked.push(command),
            _ => {}
        }
    }

    #[cfg(feature = "dialogs")]
    fn choose_files(&mut self, c: &Common<impl Program>, d: alovira_core::FileDialog) {
        let Some(open) = &self.open else { return };
        // Not every system keeps the user from asking twice.
        if self.dialogs.contains(&d.name) {
            return;
        }
        self.dialogs.push(d.name.clone());
        let (id, name, proxy) = (open.window.id(), d.name.clone(), c.proxy.clone());
        crate::dialogs::open(d, &open.window, move |files| {
            // It can only fail when the program is ending anyway.
            _ = proxy.send_event(Message::Files(id, name, files));
        });
    }

    /// Hands files to the system, which the user pulls out of the window.
    #[cfg(all(feature = "drag-files", any(windows, target_os = "macos")))]
    pub fn drag_files(&mut self, files: Vec<std::path::PathBuf>) {
        let Some(open) = &self.open else { return };
        crate::drag_files::drag(&open.window, files);
        // The system keeps the end of the drag to itself.
        self.push(Event::PointerUp);
    }

    /// Shows the window above all others.
    pub fn come_forward(&mut self) {
        let Some(open) = &self.open else { return };
        open.window.set_visible(true);
        open.window.set_minimized(false);
        open.window.focus_window();
        self.pace.need();
    }

    pub(super) fn paste(&mut self, c: &mut Common<impl Program>) {
        #[cfg(target_family = "wasm")]
        {
            let proxy = c.proxy.clone();
            // It can only fail when the program is ending anyway.
            c.clipboard.ask(move |text| _ = proxy.send_event(Message::Pasted(text)));
        }
        #[cfg(not(target_family = "wasm"))]
        if let Some(e) = crate::clipboard::pasted(&mut c.clipboard) {
            self.push(e);
        }
    }

    /// The browser gave what was copied.
    #[cfg(target_family = "wasm")]
    pub fn insert(&mut self, text: String) {
        self.push(Event::Paste(text));
    }

    /// The user wants to close the window.
    pub(super) fn close(&mut self, c: &mut Common<impl Program>) {
        #[cfg(feature = "tray")]
        if self.hides {
            let Some(open) = &self.open else {
                // Nothing can bring it back before its first frame, so it hides after that.
                self.early.push(WindowEvent::CloseRequested);
                return;
            };
            if cfg!(any(windows, target_os = "macos")) {
                open.window.set_visible(false);
            } else {
                open.window.set_minimized(true);
            }
            return;
        }
        self.closing |= c.program.close_requested(&mut self.ctx);
        self.touched = true;
    }

    /// The user wants to end the program, also when the window would only hide.
    #[cfg(any(feature = "tray", target_os = "macos"))]
    pub fn quit(&mut self, c: &mut Common<impl Program>) {
        self.closing |= c.program.close_requested(&mut self.ctx);
        self.touched = true;
        if !self.closing {
            // It has something to ask, which nobody could see otherwise.
            self.come_forward();
        }
    }

    #[cfg(feature = "dialogs")]
    pub fn answer_dialog(&mut self, name: String, files: Vec<std::path::PathBuf>) {
        self.dialogs.retain(|n| *n != name);
        self.ctx.give_files(name, files);
        self.pace.need();
        self.touched = true;
    }

    /// Does what the user wants of the tray.
    #[cfg(feature = "tray")]
    pub fn fulfil(&mut self, c: &mut Common<impl Program>, wish: crate::tray::Wish) {
        use crate::tray::Wish;
        match wish {
            Wish::Show => self.come_forward(),
            Wish::Quit => self.quit(c),
            Wish::Item(name) => {
                self.ctx.click_tray_item(name);
                self.touched = true;
                self.run_unseen(c);
            }
            #[cfg(target_os = "macos")]
            Wish::Menu(choice) => self.choose(c, choice),
        }
    }

    /// Does what the user chose in the menus at the top of the screen.
    #[cfg(target_os = "macos")]
    pub fn choose(&mut self, c: &mut Common<impl Program>, choice: crate::menu::Choice) {
        use crate::menu::Choice;
        match choice {
            Choice::Quit => self.quit(c),
            Choice::Item(name) => {
                self.ctx.click_menu_item(name);
                self.touched = true;
                self.run_unseen(c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::without_marks;

    #[test]
    fn a_message_says_what_was_written() {
        assert_eq!(without_marks("Done"), "Done");
        assert_eq!(without_marks("a < b && c > d"), "a &lt; b &amp;&amp; c &gt; d");
        let link = without_marks("<a href='http://elsewhere'>Open</a>");
        assert!(!link.contains(['<', '>']), "{link}");
    }
}
