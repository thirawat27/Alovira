//! A theme file that is read again when it changes.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::ThemeError;
use crate::context::Context;
use crate::theme::Theme;

/// A file with a theme that the window follows while the program runs, so that colors and shapes can
/// be tried without building it again.
///
/// ```no_run
/// use alovira_core::{ThemeFile, Ui};
///
/// struct Program {
///     theme: ThemeFile,
/// }
///
/// fn ui(ui: &mut Ui, program: &mut Program) {
///     if let Some(problem) = program.theme.follow(ui.ctx) {
///         ui.text(&problem.to_string(), &ui.ctx.theme.body(), ui.ctx.theme.danger);
///     }
/// }
///
/// let program = Program { theme: ThemeFile::new("theme.toml") };
/// ```
///
/// See [`Theme::from_toml`] for what can stand in it. What the user chose stays: the language, and what
/// makes things easier to read. Whether the window is dark only changes when the file says so.
#[derive(Clone, Debug)]
pub struct ThemeFile {
    path: PathBuf,
    base: Theme,
    /// The time and the length of the file when it was read, or nothing when there was none.
    seen: Option<Option<(SystemTime, u64)>>,
    next: f64,
    problem: Option<ThemeError>,
}

impl ThemeFile {
    /// Seconds between two looks at the file.
    const EVERY: f64 = 0.4;

    /// The file at this path, which may also come later.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into(), base: Theme::default(), seen: None, next: 0.0, problem: None }
    }

    /// The theme that the file changes, instead of the default one.
    pub fn on(mut self, base: Theme) -> Self {
        self.base = base;
        self
    }

    /// Where the file is.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the file if it changed, and changes the theme of the window. Call it in every frame. It
    /// looks at the file a few times in a second, which keeps the window awake. Returns what is
    /// wrong with the file, whose last good state stays on the screen.
    pub fn follow(&mut self, ctx: &mut Context) -> Option<&ThemeError> {
        let now = ctx.time();
        if self.seen.is_none() || now >= self.next {
            self.next = now + Self::EVERY;
            let state = std::fs::metadata(&self.path);
            let state = state.ok().and_then(|m| Some((m.modified().ok()?, m.len())));
            if self.seen != Some(state) {
                self.seen = Some(state);
                self.read(ctx);
            }
        }
        ctx.request_repaint_after(Duration::from_secs_f64((self.next - now).max(0.01)));
        self.problem.as_ref()
    }

    fn read(&mut self, ctx: &mut Context) {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) => {
                // Another program may hold it for a moment, so it is read again at the next look.
                self.seen = Some(None);
                let place = self.path.display().to_string();
                self.problem = Some(ThemeError::new(place, e.to_string()));
                return;
            }
        };
        let now = &ctx.theme;
        // The file starts from what the user has, so that it changes only what it names.
        let base = Theme {
            dark: now.dark,
            words: now.words,
            right_to_left: now.right_to_left,
            adaptive: now.adaptive,
            reduce_transparency: now.reduce_transparency,
            reduce_motion: now.reduce_motion,
            increase_contrast: now.increase_contrast,
            ..self.base.clone()
        };
        match base.with_toml(&text) {
            Ok(theme) => {
                ctx.theme = theme;
                self.problem = None;
                ctx.request_repaint();
            }
            Err(e) => self.problem = Some(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::context::{Repaint, Viewport};
    use crate::words::Words;

    #[test]
    fn a_window_follows_its_file() {
        let path = std::env::temp_dir().join(format!("alovira-theme-{}.toml", std::process::id()));
        _ = std::fs::remove_file(&path);
        let mut file = ThemeFile::new(&path);
        let mut ctx = Context::default();
        ctx.theme.words = &Words::THAI;
        ctx.theme.dark = true;
        let mut time = 0.0;
        let mut frame = |ctx: &mut Context, file: &mut ThemeFile| {
            time += 1.0;
            let mut told = None;
            let view = Viewport::new(vec2(100.0, 100.0), 1.0);
            let out = ctx.run(view, time, [], |ctx| told = file.follow(ctx).cloned());
            assert_ne!(out.repaint, Repaint::Wait, "it has to look again");
            told
        };
        use crate::geometry::vec2;
        assert!(frame(&mut ctx, &mut file).is_some(), "there is no file yet");
        std::fs::write(&path, "accent = \"#102030\"").expect("a file");
        assert_eq!(frame(&mut ctx, &mut file), None);
        assert_eq!(ctx.theme.accent, Color::hex(0x102030));
        assert!(ctx.theme.dark && ctx.theme.words.close == Words::THAI.close);
        std::fs::write(&path, "accent = \"#1020\" # half").expect("a file");
        assert!(frame(&mut ctx, &mut file).is_some());
        assert_eq!(ctx.theme.accent, Color::hex(0x102030), "the last good one stays");
        std::fs::write(&path, "roundness = 0.0").expect("a file");
        assert_eq!(frame(&mut ctx, &mut file), None);
        assert_eq!(ctx.theme.roundness, 0.0);
        assert_eq!(ctx.theme.accent, Theme::default().accent, "what is gone is forgotten");
        // Another program holds it for a moment, as editors do. It does not change after that.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            std::fs::write(&path, "accent = \"#405060\"").expect("a file");
            let held = std::fs::File::options().read(true).share_mode(0).open(&path);
            assert!(frame(&mut ctx, &mut file).is_some(), "it cannot be read");
            drop(held.expect("it is there"));
            assert_eq!(frame(&mut ctx, &mut file), None);
            assert_eq!(ctx.theme.accent, Color::hex(0x405060));
        }
        _ = std::fs::remove_file(&path);
    }
}
