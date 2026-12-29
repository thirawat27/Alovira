//! Keeps the size and the place of a window until the program runs again.

use std::path::{Path, PathBuf};
use std::{fs, io};

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::window::Window;

/// How a window was when it was last seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// Corner in pixels, where the system tells it.
    pub corner: Option<(i32, i32)>,
    /// Size of the content in points, which stays right when the screen has another scale.
    pub size: (f32, f32),
    /// It fills the screen. The other parts tell where it goes back to.
    pub maximized: bool,
}

impl Shape {
    /// Reads what [`Shape::to_text`] wrote. The file may come from anywhere, so odd numbers are
    /// as good as none.
    fn from_text(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let mut size = || {
            let v: f32 = words.next()?.parse().ok()?;
            (1.0..=100_000.0).contains(&v).then_some(v)
        };
        let size = (size()?, size()?);
        let maximized = match words.next()? {
            "maximized" => true,
            "normal" => false,
            _ => return None,
        };
        let mut place =
            || words.next()?.parse().ok().filter(|v| (-1_000_000..1_000_000).contains(v));
        let corner = place().zip(place());
        Some(Self { corner, size, maximized })
    }

    fn to_text(self) -> String {
        let kind = if self.maximized { "maximized" } else { "normal" };
        let corner = self.corner.map_or(String::new(), |(x, y)| format!(" {x} {y}"));
        format!("{} {} {kind}{corner}\n", self.size.0, self.size.1)
    }
}

/// The file with the [`Shape`] of a window.
#[derive(Debug)]
pub struct Kept {
    file: PathBuf,
    shape: Option<Shape>,
}

impl Kept {
    pub fn open(file: &Path) -> Self {
        let text = fs::read_to_string(file).unwrap_or_default();
        Self { file: file.into(), shape: Shape::from_text(&text) }
    }

    pub fn shape(&self) -> Option<Shape> {
        self.shape
    }

    /// Notes how the window is now.
    pub fn look(&mut self, window: &Window) {
        // Under X11, a hidden window does not know that it was maximized.
        let hidden = window.is_visible() == Some(false);
        if hidden || window.is_minimized() == Some(true) || window.fullscreen().is_some() {
            return;
        }
        if window.is_maximized() {
            if let Some(s) = &mut self.shape {
                s.maximized = true;
            }
            return;
        }
        let size: LogicalSize<f32> = window.inner_size().to_logical(window.scale_factor());
        if size.width >= 1.0 && size.height >= 1.0 {
            let corner = window.outer_position().ok().map(|p| (p.x, p.y));
            let size = (size.width, size.height);
            self.shape = Some(Shape { corner, size, maximized: false });
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(shape) = self.shape else { return Ok(()) };
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&self.file, shape.to_text())
    }
}

/// Whether the middle of the title bar would be on a screen, so that the user can reach it.
pub fn is_reachable(window: &Window, corner: PhysicalPosition<i32>) -> bool {
    let grip = (corner.x + (window.outer_size().width / 2) as i32, corner.y + 12);
    window.available_monitors().any(|m| {
        let (from, size) = (m.position(), m.size());
        (from.x..from.x + size.width as i32).contains(&grip.0)
            && (from.y..from.y + size.height as i32).contains(&grip.1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_comes_back_from_its_text() {
        for corner in [None, Some((-1500, 20))] {
            for maximized in [false, true] {
                let shape = Shape { corner, size: (900.5, 600.0), maximized };
                assert_eq!(Shape::from_text(&shape.to_text()), Some(shape));
            }
        }
    }

    #[test]
    fn odd_files_are_ignored() {
        let texts =
            ["", "900", "900 600", "0 600 normal", "NaN 600 normal", "inf 1 normal", "a b c"];
        for text in texts {
            assert_eq!(Shape::from_text(text), None, "{text:?}");
        }
        let far = Shape::from_text("900 600 normal 99999999999 4").unwrap();
        assert_eq!(far.corner, None);
    }

    #[test]
    fn the_file_is_made_with_its_folder() {
        let folder = std::env::temp_dir().join(format!("alovira-kept-{}", std::process::id()));
        let file = folder.join("deep/window.txt");
        let mut kept = Kept::open(&file);
        assert_eq!(kept.shape(), None);
        kept.save().unwrap();
        assert!(!file.exists(), "there is nothing to keep yet");
        let shape = Shape { corner: Some((4, 5)), size: (300.0, 200.0), maximized: false };
        kept.shape = Some(shape);
        kept.save().unwrap();
        assert_eq!(Kept::open(&file).shape(), Some(shape));
        fs::remove_dir_all(folder).unwrap();
    }
}
