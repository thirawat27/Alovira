//! Why an application could not open its window.

use std::fmt;

use alovira_wgpu::GpuError;

/// What went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// There is no connection to the window system, for example because there is no screen.
    WindowSystem,
    /// The system gave no window.
    Window,
    /// No graphics card can draw. Most often its driver is missing or too old.
    GraphicsCard,
    /// The window system stopped while the program ran.
    Stopped,
    /// Another program has the port that this one wants to listen on.
    Port,
}

/// Why a program could not start or go on. Its text is for people, and [`Error::kind`] for the
/// program.
#[derive(Clone, Debug)]
pub struct Error {
    kind: ErrorKind,
    text: String,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, text: impl fmt::Display) -> Self {
        Self { kind, text: text.to_string() }
    }

    /// What went wrong.
    pub const fn kind(&self) -> ErrorKind {
        self.kind
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Error {}

impl From<GpuError> for Error {
    fn from(e: GpuError) -> Self {
        Self::new(ErrorKind::GraphicsCard, e)
    }
}

pub(super) fn no_window(e: impl fmt::Display) -> Error {
    Error::new(ErrorKind::Window, format_args!("no window: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kind is for the program. People read the same text as before there were kinds.
    #[test]
    fn errors_tell_what_went_wrong() {
        let e = Error::from(GpuError::NoAdapter("nothing here".into()));
        assert_eq!(e.kind(), ErrorKind::GraphicsCard);
        assert_eq!(e.to_string(), "no usable graphics adapter: nothing here");
        let e = no_window("too many");
        assert_eq!((e.kind(), e.to_string().as_str()), (ErrorKind::Window, "no window: too many"));
    }
}
