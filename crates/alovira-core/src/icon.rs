//! Icons on a 24 by 24 grid: the built in ones, drawn for Alovira, and those of a program.

use zeno::{Cap, Command, Fill, Format, Join, Mask, PathData, Stroke, Transform, Vector};

macro_rules! icons {
    ($($name:ident $label:literal $style:ident $path:literal)*) => {
        /// A vector icon: a built in one, or your own from [`Icon::line`], [`Icon::solid`] or
        /// [`Icon::layers`].
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[allow(missing_docs)]
        #[non_exhaustive]
        pub enum Icon {
            $($name,)*
            /// One that is not built in.
            Own(OwnIcon),
        }

        impl Icon {
            /// Every built in icon.
            pub const ALL: &[Self] = &[$(Self::$name,)*];

            /// Name in plain words, read by screen readers.
            pub const fn label(self) -> &'static str {
                match self {
                    $(Self::$name => $label,)*
                    Self::Own(own) => own.label,
                }
            }

            const fn shape(self) -> Layers {
                match self {
                    $(Self::$name => Layers::One(Layer::new(Style::$style, $path)),)*
                    Self::Own(own) => own.layers,
                }
            }
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Style {
    Line,
    Solid,
}

/// What an icon of a program looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OwnIcon {
    label: &'static str,
    layers: Layers,
    /// Thickness of the lines in hundredths of what the drawing says.
    weight: u16,
}

impl OwnIcon {
    const fn new(label: &'static str, layers: Layers) -> Self {
        Self { label, layers, weight: 100 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Layers {
    One(Layer),
    Many(&'static [Layer]),
}

/// One part of an icon that [`Icon::layers`] puts on top of the parts before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Layer {
    path: &'static str,
    style: Style,
    /// Thickness of the lines in hundredths.
    width: u16,
    cut: bool,
}

impl Layer {
    const fn new(style: Style, path: &'static str) -> Self {
        Self { path, style, width: 190, cut: false }
    }

    /// Lines along a path like that of [`Icon::line`].
    pub const fn line(path: &'static str) -> Self {
        Self::new(Style::Line, path)
    }

    /// Filled shapes, like those of [`Icon::solid`].
    pub const fn solid(path: &'static str) -> Self {
        Self::new(Style::Solid, path)
    }

    /// How thick the lines are. Without it they are 1.9.
    pub const fn width(self, width: f32) -> Self {
        Self { width: (width * 100.0 + 0.5) as u16, ..self }
    }

    /// Takes its shape away from the layers before it, instead of adding to them.
    pub const fn cut(self) -> Self {
        Self { cut: true, ..self }
    }

    /// Draws it with lines that are `weight` times as thick.
    fn rasterize(self, side: u32, weight: f32) -> Vec<u8> {
        debug_assert!(is_path(self.path), "an icon has a mistake in its path: {}", self.path);
        let scale = side as f32 / 24.0;
        let mut pixels = vec![0; (side * side) as usize];
        let mut line = Stroke::new(f32::from(self.width) / 100.0 * weight);
        line.cap(Cap::Round).join(Join::Round);
        let path = commands(self.path);
        let mut mask = Mask::new(&path);
        match self.style {
            Style::Line => mask.style(line),
            Style::Solid => mask.style(Fill::NonZero),
        };
        mask.format(Format::Alpha)
            .size(side, side)
            .transform(Some(Transform::scale(scale, scale)))
            .render_into(&mut pixels, None);
        pixels
    }
}

icons! {
    Plus "Add" Line "M12 5V19M5 12H19"
    Minus "Remove" Line "M5 12H19"
    Close "Close" Line "M6.5 6.5L17.5 17.5M17.5 6.5L6.5 17.5"
    Check "Done" Line "M5 12.8L10 17.5L19 7"
    ChevronUp "Up" Line "M6 15L12 9L18 15"
    ChevronDown "Down" Line "M6 9L12 15L18 9"
    ChevronLeft "Back" Line "M15 6L9 12L15 18"
    ChevronRight "Next" Line "M9 6L15 12L9 18"
    ChevronUpDown "Choose" Line "M8 9.5L12 5.5L16 9.5M8 14.5L12 18.5L16 14.5"
    ArrowUp "Up" Line "M12 19V5M6 11L12 5L18 11"
    ArrowDown "Down" Line "M12 5V19M6 13L12 19L18 13"
    ArrowLeft "Left" Line "M19 12H5M11 6L5 12L11 18"
    ArrowRight "Right" Line "M5 12H19M13 6L19 12L13 18"
    More "More" Solid "M3.6 12A1.8 1.8 0 1 0 7.2 12A1.8 1.8 0 1 0 3.6 12ZM10.2 12A1.8 1.8 0 1 0 13.8 12A1.8 1.8 0 1 0 10.2 12ZM16.8 12A1.8 1.8 0 1 0 20.4 12A1.8 1.8 0 1 0 16.8 12Z"
    Search "Search" Line "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5ZM15.4 15.4L20.5 20.5"
    Home "Home" Solid "M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"
    Grid "Grid" Solid "M5 3.5H9Q10.8 3.5 10.8 5.3V9Q10.8 10.8 9 10.8H5.3Q3.5 10.8 3.5 9V5.3Q3.5 3.5 5 3.5ZM15 3.5H18.7Q20.5 3.5 20.5 5.3V9Q20.5 10.8 18.7 10.8H15Q13.2 10.8 13.2 9V5.3Q13.2 3.5 15 3.5ZM5.3 13.2H9Q10.8 13.2 10.8 15V18.7Q10.8 20.5 9 20.5H5.3Q3.5 20.5 3.5 18.7V15Q3.5 13.2 5.3 13.2ZM15 13.2H18.7Q20.5 13.2 20.5 15V18.7Q20.5 20.5 18.7 20.5H15Q13.2 20.5 13.2 18.7V15Q13.2 13.2 15 13.2Z"
    List "List" Line "M9 6H20M9 12H20M9 18H20M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"
    Menu "Menu" Line "M4 7H20M4 12H20M4 17H20"
    Sliders "Options" Line "M3 7H12.5M17.5 7H21M3 17H6.5M11.5 17H21M12.5 7A2.5 2.5 0 1 0 17.5 7A2.5 2.5 0 1 0 12.5 7ZM6.5 17A2.5 2.5 0 1 0 11.5 17A2.5 2.5 0 1 0 6.5 17Z"
    Gear "Settings" Line "M10.5 3H13.5L14.1 5.7L16 6.5L18.4 5L20.4 7.1L18.9 9.4L19.6 11.2L22 12V13.8L19.6 14.3L18.8 16.2L20.2 18.5L18.1 20.4L15.9 18.9L14 19.7L13.5 22H10.5L9.9 19.7L8 18.9L5.8 20.3L3.7 18.3L5.1 16.1L4.3 14.2L2 13.7V10.8L4.3 10.2L5.1 8.4L3.7 6.2L5.7 4.2L8 5.6L9.8 4.8ZM9 12.4A3 3 0 1 0 15 12.4A3 3 0 1 0 9 12.4Z"
    Layers "Layers" Line "M13.6 4.33L19.4 7.37C20.39 7.88 20.39 8.53 19.41 9.05L13.59 12.15Q12 13 10.41 12.15L4.59 9.05C3.61 8.53 3.61 7.88 4.6 7.37L10.4 4.33Q12 3.5 13.6 4.33ZM3 12.3L10.4 16.17Q12 17 13.6 16.17L21 12.3M3 16.3L10.4 20.17Q12 21 13.6 20.17L21 16.3"
    Window "Window" Line "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"
    Maximize "Maximize" Line "M7 5H17Q19 5 19 7V17Q19 19 17 19H7Q5 19 5 17V7Q5 5 7 5Z"
    Pin "Keep on top" Line "M14 3.5L20.5 10M15.5 5L11.64 8.86Q11 9.5 10.12 9.68L6.88 10.32C6.33 10.43 6.24 10.74 6.64 11.14L12.86 17.36C13.26 17.76 13.57 17.67 13.68 17.12L14.32 13.88Q14.5 13 15.14 12.36L19 8.5M9.5 14.5L4 20"
    Sidebar "Sidebar" Line "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM9.5 4.5V19.5"
    Keyboard "Keyboard" Line "M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6ZM6.5 10H6.6M10.2 10H10.3M13.8 10H13.9M17.4 10H17.5M8 14.2H16"
    Palette "Appearance" Line "M12 3C6.9 3 3 6.9 3 12S6.9 21 12 21C13.7 21 14.3 19.8 13.7 18.5C13 17 14 15.5 15.7 15.5H18C19.8 15.5 21 14.2 21 12C21 6.9 17.1 3 12 3ZM7.3 12.5H7.4M9 8H9.1M14 7.2H14.1M17.2 10.8H17.3"
    Drop "Drop" Solid "M10.38 3.63C8.09 6.65 5 11.32 5 14.7C5 18.57 8.13 21.7 12 21.7C15.87 21.7 19 18.57 19 14.7C19 11.32 15.91 6.65 13.62 3.63Q12 1.6 10.38 3.63Z"
    Leaf "Leaf" Line "M5 19C4.05 10.48 8.49 5.09 18.3 4.12Q20 4 20.03 5.7C19.91 14.67 15.04 19.85 7.5 17.5M4 21C6 16 9.5 12 14.5 9.5"
    Bell "Notifications" Line "M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"
    Trash "Delete" Line "M4 6.5H20M9 6.5V5Q9 3.5 10.5 3.5H13.5Q15 3.5 15 5V6.5M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5M10 10.5V16.5M14 10.5V16.5"
    Share "Share" Line "M12 15V3.5M8 7L12 3.5L16 7M8.5 10.5H7Q5 10.5 5 12.5V18.5Q5 20.5 7 20.5H17Q19 20.5 19 18.5V12.5Q19 10.5 17 10.5H15.5"
    Copy "Copy" Line "M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5M5.5 15.5Q3.5 15.5 3.5 13.5V6Q3.5 3.5 6 3.5H13.5Q15.5 3.5 15.5 5.5"
    Pencil "Edit" Line "M4.26 18.83L4.74 16.67Q5 15.5 5.85 14.65L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L9.35 18.15Q8.5 19 7.33 19.26L5.17 19.74C4.34 19.92 4.08 19.66 4.26 18.83ZM14 6.5L17.5 10"
    Download "Download" Line "M12 3.5V15M7.5 10.8L12 15.2L16.5 10.8M4.5 20H19.5"
    Refresh "Refresh" Line "M19.5 12A7.5 7.5 0 1 1 17 6.4L19.5 8.8M19.5 4V8.8H14.7"
    Link "Link" Line "M10 14A4.2 4.2 0 0 0 16 14L19.4 10.6A4.2 4.2 0 0 0 13.4 4.6L12 6M14 10A4.2 4.2 0 0 0 8 10L4.6 13.4A4.2 4.2 0 0 0 10.6 19.4L12 18"
    Folder "Folder" Line "M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"
    Document "Document" Line "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"
    Mail "Mail" Line "M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"
    Chat "Messages" Line "M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"
    Phone "Phone" Line "M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"
    User "Person" Solid "M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"
    Calendar "Calendar" Line "M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"
    Clock "Time" Line "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 7V12L15.5 14"
    Star "Star" Solid "M13.28 4.3L14.01 5.77Q15.29 8.37 18.16 8.79L19.78 9.02C21.46 9.27 21.79 10.28 20.58 11.46L19.4 12.61Q17.33 14.63 17.82 17.49L18.09 19.1C18.38 20.77 17.52 21.4 16.02 20.61L14.57 19.85Q12 18.5 9.43 19.85L7.98 20.61C6.48 21.4 5.62 20.77 5.91 19.1L6.18 17.49Q6.67 14.63 4.6 12.61L3.42 11.46C2.21 10.28 2.54 9.27 4.22 9.02L5.84 8.79Q8.71 8.37 9.99 5.77L10.72 4.3C11.47 2.78 12.53 2.78 13.28 4.3Z"
    Heart "Favorite" Solid "M10.07 20.18C4.88 16.2 2.4 12.76 2.4 9C2.4 6 4.7 3.8 7.4 3.8C8.57 3.8 9.6 4.14 10.46 4.78Q12 6.6 13.54 4.78C14.4 4.14 15.43 3.8 16.6 3.8C19.3 3.8 21.6 6 21.6 9C21.6 12.76 19.12 16.2 13.93 20.18Q12 21.6 10.07 20.18Z"
    Bookmark "Bookmark" Line "M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"
    Photo "Photo" Line "M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4ZM3.5 17L8.29 12.21Q9 11.5 9.71 12.21L12.79 15.29Q13.5 16 14.21 15.29L15.29 14.21Q16 13.5 16.71 14.21L20.5 18M14.3 8.8C14.3 9.46 14.84 10 15.5 10C16.16 10 16.7 9.46 16.7 8.8C16.7 8.14 16.16 7.6 15.5 7.6C14.84 7.6 14.3 8.14 14.3 8.8Z"
    Camera "Camera" Line "M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5ZM8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z"
    Microphone "Microphone" Line "M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3ZM5.5 11.5C5.5 15.3 8.3 18 12 18S18.5 15.3 18.5 11.5M12 18V21"
    Music "Music" Line "M9 17.5V5.5L19.5 3.5V15.5M4 17.5A2.5 2.5 0 1 0 9 17.5A2.5 2.5 0 1 0 4 17.5ZM14.5 15.5A2.5 2.5 0 1 0 19.5 15.5A2.5 2.5 0 1 0 14.5 15.5Z"
    Play "Play" Solid "M9.77 3.88L19.43 9.72C22.01 11.28 22.01 12.72 19.43 14.28L9.77 20.12C7.32 21.6 6 20.85 6 18L6 6C6 3.15 7.32 2.4 9.77 3.88Z"
    Pause "Pause" Solid "M7 4H8.6Q10 4 10 5.4V18.6Q10 20 8.6 20H7Q5.6 20 5.6 18.6V5.4Q5.6 4 7 4ZM15.4 4H17Q18.4 4 18.4 5.4V18.6Q18.4 20 17 20H15.4Q14 20 14 18.6V5.4Q14 4 15.4 4Z"
    Forward "Forward" Solid "M4.2 5.4L10.6 10.2Q13 12 10.6 13.8L4.2 18.6C2.78 19.66 1.8 19.17 1.8 17.4L1.8 6.6C1.8 4.83 2.78 4.34 4.2 5.4ZM14 5.4L20.4 10.2Q22.8 12 20.4 13.8L14 18.6C12.58 19.66 11.6 19.17 11.6 17.4L11.6 6.6C11.6 4.83 12.58 4.34 14 5.4Z"
    Backward "Backward" Solid "M19.8 5.4L13.4 10.2Q11 12 13.4 13.8L19.8 18.6C21.22 19.66 22.2 19.17 22.2 17.4L22.2 6.6C22.2 4.83 21.22 4.34 19.8 5.4ZM10 5.4L3.6 10.2Q1.2 12 3.6 13.8L10 18.6C11.42 19.66 12.4 19.17 12.4 17.4L12.4 6.6C12.4 4.83 11.42 4.34 10 5.4Z"
    Speaker "Volume" Line "M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8ZM15.5 9Q17.5 12 15.5 15M18.3 6.5Q22 12 18.3 17.5"
    Sun "Light" Line "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12ZM12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7"
    Moon "Dark" Solid "M21.09 16.93C19.16 20.08 15.6 22.04 11.73 21.78C6.62 21.44 2.56 17.38 2.22 12.27C1.96 8.4 3.92 4.84 7.06 2.91C8.41 2.38 9.25 3.38 8.46 4.6C7.32 7.62 7.97 11.17 10.4 13.6C12.83 16.03 16.38 16.68 19.4 15.54C20.62 14.75 21.62 15.59 21.09 16.93Z"
    Cloud "Cloud" Line "M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"
    Bolt "Power" Solid "M12.17 3.43L5.99 11.27C4.84 12.73 5.36 13.8 7.22 13.8L7.78 13.8Q11 13.8 10.54 16.99L10.12 19.84C9.94 21.05 11.07 21.54 11.83 20.57L18.01 12.73C19.16 11.27 18.64 10.2 16.78 10.2L16.22 10.2Q13 10.2 13.46 7.01L13.88 4.16C14.06 2.95 12.93 2.46 12.17 3.43Z"
    Wifi "Wi-Fi" Line "M3 9.5Q12 1.8 21 9.5M6.3 13.2Q12 8.2 17.7 13.2M9.4 16.7Q12 14.6 14.6 16.7M12 19.8H12.1"
    Bluetooth "Bluetooth" Line "M7 7.5L17 16.5L12 21V3L17 7.5L7 16.5"
    Airplane "Airplane mode" Solid "M11.55 1.4L12.45 1.4Q13.8 1.4 13.8 2.75L13.8 7.45Q13.8 8.8 14.96 9.49L21.09 13.14Q22.2 13.8 22.2 15.09L22.2 15.31Q22.2 16.6 20.95 16.27L15.11 14.74Q13.8 14.4 13.73 15.75L13.67 17.05Q13.6 18.4 14.74 19.13L15.55 19.65Q16.4 20.2 16.4 21.21L16.4 21.39Q16.4 22.4 15.42 22.13L13.3 21.56Q12 21.2 10.7 21.56L8.58 22.13Q7.6 22.4 7.6 21.39L7.6 21.21Q7.6 20.2 8.45 19.65L9.26 19.13Q10.4 18.4 10.33 17.05L10.27 15.75Q10.2 14.4 8.89 14.74L3.05 16.27Q1.8 16.6 1.8 15.31L1.8 15.09Q1.8 13.8 2.91 13.14L9.04 9.49Q10.2 8.8 10.2 7.45L10.2 2.75Q10.2 1.4 11.55 1.4Z"
    Location "Location" Line "M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"
    Eye "Visible" Line "M3.5 10.51Q7.17 5.5 12 5.5Q16.83 5.5 20.5 10.51Q21.5 12 20.5 13.49Q16.83 18.5 12 18.5Q7.17 18.5 3.5 13.49Q2.5 12 3.5 10.51ZM9.2 12C9.2 13.55 10.45 14.8 12 14.8C13.55 14.8 14.8 13.55 14.8 12C14.8 10.45 13.55 9.2 12 9.2C10.45 9.2 9.2 10.45 9.2 12Z"
    Lock "Locked" Line "M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7.5A4 4 0 0 1 16 7.5V10.5"
    Info "Information" Line "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 11V16.5M12 7.6H12.1"
    Warning "Warning" Line "M13.82 5.51L20.78 17.39C21.98 19.43 21.36 20.5 19 20.5L5 20.5C2.64 20.5 2.02 19.43 3.22 17.39L10.18 5.51C11.39 3.43 12.61 3.43 13.82 5.51ZM12 9.3V13.6M12 16.6H12.1"
    Code "Code" Line "M8 7L3 12L8 17M16 7L21 12L16 17M13.7 4.5L10.3 19.5"
    Cart "Cart" Line "M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"
    Save "Save" Line "M5.5 3.5H15.5L20.5 8.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5V5.5Q3.5 3.5 5.5 3.5ZM7.5 20.5V14Q7.5 13 8.5 13H15.5Q16.5 13 16.5 14V20.5M8 3.5V8H14"
    Print "Print" Line "M7 8.5V3.5H17V8.5M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17M7 14H17V20.5H7ZM17.3 11.3H17.4"
    Upload "Upload" Line "M12 15.5V4M7.5 8.2L12 3.8L16.5 8.2M4.5 20H19.5"
    Undo "Undo" Line "M8 4.5L3.5 9L8 13.5M3.5 9H14.5A5.5 5.5 0 0 1 14.5 20H8.5"
    Redo "Redo" Line "M16 4.5L20.5 9L16 13.5M20.5 9H9.5A5.5 5.5 0 0 0 9.5 20H15.5"
    Cut "Cut" Line "M3.5 6.5A3 3 0 1 0 9.5 6.5A3 3 0 1 0 3.5 6.5ZM3.5 17.5A3 3 0 1 0 9.5 17.5A3 3 0 1 0 3.5 17.5ZM8.9 8.4L20 17.5M8.9 15.6L20 6.5"
    Paste "Paste" Line "M8.5 5H7Q5 5 5 7V18.5Q5 20.5 7 20.5H17Q19 20.5 19 18.5V7Q19 5 17 5H15.5M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3ZM9 12H15M9 16H13"
    Filter "Filter" Line "M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z"
    Sort "Sort" Line "M7 4.5V19.5M3.5 16L7 19.5L10.5 16M13.5 6H20.5M13.5 12H18.5M13.5 18H16.5"
    Table "Table" Line "M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"
    Database "Database" Line "M4.5 6A7.5 2.8 0 1 0 19.5 6A7.5 2.8 0 1 0 4.5 6ZM4.5 6V18A7.5 2.8 0 0 0 19.5 18V6M4.5 12A7.5 2.8 0 0 0 19.5 12"
    BarChart "Bar chart" Line "M4 20H20M7 16V11.5M12 16V4.5M17 16V8"
    LineChart "Line chart" Line "M3.5 3.5L3.5 18.5Q3.5 20.5 5.5 20.5L20.5 20.5M7.5 15L10.88 10.78Q11.5 10 12.21 10.71L13.79 12.29Q14.5 13 15.15 12.24L20 6.5"
    PieChart "Pie chart" Line "M9.03 4.87C5.46 5.86 2.92 9.18 3.04 13.01C3.17 17.35 6.65 20.83 10.99 20.96C14.82 21.08 18.14 18.54 19.13 14.97Q19.4 13.5 17.9 13.5L12 13.5Q10.5 13.5 10.5 12L10.5 6.1Q10.5 4.6 9.03 4.87ZM15.97 3.08C18.34 3.8 20.2 5.66 20.91 8.03Q21.2 9.5 19.7 9.5L16 9.5Q14.5 9.5 14.5 8L14.5 4.3Q14.5 2.8 15.97 3.08Z"
    ZoomIn "Zoom in" Line "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5ZM15.4 15.4L20.5 20.5M10.5 7.8V13.2M7.8 10.5H13.2"
    ZoomOut "Zoom out" Line "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5ZM15.4 15.4L20.5 20.5M7.8 10.5H13.2"
    Attach "Attach" Line "M18.83 12.63L14.15 17.84A5.5 5.5 0 0 1 5.97 10.47L11.33 4.53A3.75 3.75 0 0 1 16.9 9.55L11.88 15.12A2 2 0 0 1 8.91 12.45L13.26 7.61"
    Send "Send" Line "M20.12 5.45L15.38 18.55C14.91 19.87 13.93 19.94 13.28 18.71L11.72 15.79Q10.5 13.5 8.21 12.28L5.29 10.72C4.06 10.07 4.13 9.09 5.45 8.62L18.55 3.88C19.93 3.39 20.61 4.07 20.12 5.45ZM10.5 13.5L19.6 4.4"
    Tag "Tag" Line "M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"
    Flag "Flag" Line "M5.5 21V4M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5"
    Team "People" Solid "M5 8A3.6 3.6 0 1 0 12.2 8A3.6 3.6 0 1 0 5 8ZM1.8 18.6Q1.8 13.6 8.6 13.6T15.4 18.6Q15.4 20 14 20H3.2Q1.8 20 1.8 18.6ZM14 11.2A3.4 3.4 0 1 0 14 4.8A5.6 5.6 0 0 1 14 11.2ZM17.4 20H20.8Q22.2 20 22.2 18.6Q22.2 14 16 13.6Q17.6 15.4 17.6 18.4Q17.6 19.3 17.4 20Z"
    Globe "World" Line "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"
    Unlock "Unlocked" Line "M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7A4 4 0 0 1 15.6 5.3"
    Key "Key" Line "M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5ZM11.2 12.3L20 3.5M16 7.5L19 10.5"
    Shield "Protection" Line "M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56ZM8.8 11.8L10.1 13.1Q11.2 14.2 12.25 13.05L15.4 9.6"
    EyeOff "Hidden" Line "M4 4L20 20M9.8 5.8Q10.9 5.5 12 5.5Q17.5 5.5 21.5 12Q20.3 13.9 18.8 15.3M6 7.6Q4 9.3 2.5 12Q6.5 18.5 12 18.5Q14 18.5 15.7 17.6M10 10A2.8 2.8 0 0 0 14 14"
    Help "Help" Line "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM9.4 9.6A2.6 2.6 0 1 1 13.3 11.8Q12 12.6 12 13.8M12 16.8H12.1"
    SignOut "Sign out" Line "M10 4H6.5Q4.5 4 4.5 6V18Q4.5 20 6.5 20H10M10 12H20M16 7.5L20.5 12L16 16.5"
    Terminal "Terminal" Line "M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM7 9L10 12L7 15M12.5 15H16.5"
    Bug "Bug" Line "M8.5 8.5A3.5 3.5 0 0 1 15.5 8.5M8 8.5H16Q17.5 8.5 17.5 10V14.5A5.5 5.5 0 0 1 6.5 14.5V10Q6.5 8.5 8 8.5ZM12 12.5V20M6.5 13.5H3M17.5 13.5H21M6.7 10.5L4 7.5M17.3 10.5L20 7.5M7.5 17.5L4.5 20.5M16.5 17.5L19.5 20.5"
    Display "Display" Line "M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"
    Processor "Processor" Line "M8 6H16Q18 6 18 8V16Q18 18 16 18H8Q6 18 6 16V8Q6 6 8 6ZM10 10H14V14H10ZM9.5 2.8V6M14.5 2.8V6M9.5 18V21.2M14.5 18V21.2M2.8 9.5H6M2.8 14.5H6M18 9.5H21.2M18 14.5H21.2"
    Drive "Drive" Line "M3 13.5L6 5.8Q6.5 4.5 7.9 4.5H16.1Q17.5 4.5 18 5.8L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5ZM3 13.5H21M7 16.5H7.1M11 16.5H17"
    Video "Video" Line "M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"
    Stop "Stop" Solid "M7 5H17Q19 5 19 7V17Q19 19 17 19H7Q5 19 5 17V7Q5 5 7 5Z"
    Repeat "Repeat" Line "M17 2.8L20.5 6.3L17 9.8M20.5 6.3H7.5Q3.5 6.3 3.5 10.3V11.5M7 21.2L3.5 17.7L7 14.2M3.5 17.7H16.5Q20.5 17.7 20.5 13.7V12.5"
}

impl Icon {
    /// What points the other way, for what is read from the right. Everything else stays as it is.
    pub(crate) const fn opposite(self) -> Self {
        match self {
            Self::ChevronLeft => Self::ChevronRight,
            Self::ChevronRight => Self::ChevronLeft,
            Self::ArrowLeft => Self::ArrowRight,
            Self::ArrowRight => Self::ArrowLeft,
            other => other,
        }
    }

    /// An icon made of lines, which are as thick as those of the built in ones.
    ///
    /// The path is what stands in the `d` of an SVG path, on a grid from 0 to 24 with y downwards.
    /// Stay 1.5 away from the sides, or the lines are cut off. Screen readers say the label.
    ///
    /// ```
    /// use alovira_core::Icon;
    ///
    /// const TENT: Icon = Icon::line("Camping", "M12 4.5L21 19.5H3ZM8.5 19.5L12 13L15.5 19.5");
    /// ```
    ///
    /// A program that is built for debugging panics when it draws a path with a mistake. Others draw
    /// the part before the mistake.
    pub const fn line(label: &'static str, path: &'static str) -> Self {
        Self::Own(OwnIcon::new(label, Layers::One(Layer::line(path))))
    }

    /// An icon made of filled shapes. Everything else is like [`Icon::line`].
    ///
    /// A shape inside of another one is a hole if it goes around the other way.
    pub const fn solid(label: &'static str, path: &'static str) -> Self {
        Self::Own(OwnIcon::new(label, Layers::One(Layer::solid(path))))
    }

    /// An icon of several layers, each on top of those before it.
    ///
    /// ```
    /// use alovira_core::{Icon, Layer};
    ///
    /// // A full circle with a hole in the form of a plus.
    /// const ADD: Icon = Icon::layers("Add", &[
    ///     Layer::solid("M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z"),
    ///     Layer::line("M12 7.5V16.5M7.5 12H16.5").cut(),
    /// ]);
    /// ```
    pub const fn layers(label: &'static str, layers: &'static [Layer]) -> Self {
        Self::Own(OwnIcon::new(label, Layers::Many(layers)))
    }

    /// The same icon with thinner or thicker lines. 1 is what the drawing says, 0.7 suits large
    /// icons and light text, and 1.3 suits bold text. Those of a program and the built in ones can
    /// both have it.
    ///
    /// Filled shapes stay as they are. The weight is kept between 0.3 and 2.
    ///
    /// ```
    /// use alovira_core::Icon;
    ///
    /// const LIGHT_SEARCH: Icon = Icon::Search.weight(0.7);
    /// assert_eq!(LIGHT_SEARCH.label(), Icon::Search.label());
    /// ```
    pub const fn weight(self, weight: f32) -> Self {
        let weight = if weight.is_nan() { 1.0 } else { weight.clamp(0.3, 2.0) };
        let weight = (weight * 100.0 + 0.5) as u16;
        Self::Own(OwnIcon { label: self.label(), layers: self.shape(), weight })
    }

    /// Draws the icon into a square of coverage values with `side` pixels per side.
    pub fn rasterize(self, side: u32) -> Vec<u8> {
        let side = side.clamp(1, 1024);
        let weight = match self {
            Self::Own(own) => f32::from(own.weight) / 100.0,
            _ => 1.0,
        };
        let layers = match self.shape() {
            Layers::One(layer) => return layer.rasterize(side, weight),
            Layers::Many(layers) => layers,
        };
        let mut pixels = vec![0; (side * side) as usize];
        for layer in layers {
            for (below, over) in pixels.iter_mut().zip(layer.rasterize(side, weight)) {
                let kept = (u32::from(*below) * (255 - u32::from(over)) + 127) / 255;
                *below = if layer.cut { kept as u8 } else { kept as u8 + over };
            }
        }
        pixels
    }
}

/// The parts of a path. What lies far outside of the grid is moved closer, because `zeno` cannot
/// count that far.
fn commands(path: &str) -> Vec<Command> {
    let near = |v: Vector| Vector::new(v.x.clamp(-240.0, 264.0), v.y.clamp(-240.0, 264.0));
    path.commands()
        .map(|c| match c {
            Command::MoveTo(to) => Command::MoveTo(near(to)),
            Command::LineTo(to) => Command::LineTo(near(to)),
            Command::QuadTo(c, to) => Command::QuadTo(near(c), near(to)),
            Command::CurveTo(a, b, to) => Command::CurveTo(near(a), near(b), near(to)),
            Command::Close => Command::Close,
        })
        .collect()
}

/// Whether a path can be read to its end.
fn is_path(path: &str) -> bool {
    // Numbers that are missing at the end only count as a mistake if something follows.
    zeno::validate_svg(&format!("{path} ZZ")).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(icon: Icon) -> &'static str {
        match icon.shape() {
            Layers::One(layer) => layer.path,
            Layers::Many(_) => panic!("built in icons have one layer"),
        }
    }

    #[test]
    fn lines_are_as_thick_as_asked_for() {
        const ADD: Icon = Icon::layers("Add", &[Layer::line("M4 12H20"), Layer::line("M12 4V20")]);
        const THIN: Icon = ADD.weight(0.5);
        let ink = |i: Icon| i.rasterize(96).iter().map(|v| u32::from(*v)).sum::<u32>();
        for icon in [Icon::Plus, Icon::line("Dash", "M4 12H20"), ADD] {
            assert!(ink(icon.weight(0.5)) < ink(icon) * 6 / 10, "{icon:?}");
            assert!(ink(icon.weight(1.5)) > ink(icon) * 14 / 10, "{icon:?}");
            assert_eq!(icon.weight(1.0).rasterize(48), icon.rasterize(48));
            assert_eq!(icon.weight(0.5).weight(1.5).rasterize(48), icon.weight(1.5).rasterize(48));
        }
        assert_eq!(THIN.label(), "Add");
        for odd in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
            assert!(ink(Icon::Plus.weight(odd)) > 0, "{odd}");
        }
        // Filled shapes have no lines that could be thinner.
        const FULL: Icon = Icon::solid("Full", "M4 4H20V20H4Z");
        assert_eq!(FULL.weight(0.5).rasterize(48), FULL.rasterize(48));
    }

    #[test]
    fn layers_add_to_each_other_and_cut_holes() {
        const SQUARE: &str = "M4 4H20V20H4Z";
        const LEFT: &str = "M4 4H12V20H4Z";
        const RIGHT: &str = "M12 4H20V20H12Z";
        const WHOLE: Icon = Icon::layers("Whole", &[Layer::solid(LEFT), Layer::solid(RIGHT)]);
        const HALF: Icon = Icon::layers("Half", &[Layer::solid(SQUARE), Layer::solid(RIGHT).cut()]);
        const AGAIN: Icon = Icon::layers(
            "Again",
            &[Layer::solid(SQUARE), Layer::solid(SQUARE).cut(), Layer::solid(LEFT)],
        );
        let solid = |path| Icon::solid("", path).rasterize(48);
        assert_eq!(WHOLE.rasterize(48), solid(SQUARE));
        assert_eq!(HALF.rasterize(48), solid(LEFT));
        assert_eq!(AGAIN.rasterize(48), solid(LEFT));
        assert_eq!(Icon::layers("Nothing", &[]).rasterize(4), [0; 16]);
        const HOLE: Icon = Icon::layers("Hole", &[Layer::solid(SQUARE).cut()]);
        assert_eq!(HOLE.rasterize(4), [0; 16]);
        // Where two soft edges meet, the sum must not run over.
        const TWICE: Icon =
            Icon::layers("Twice", &[Layer::line("M3 5L21 20"), Layer::line("M3 5L21 20")]);
        let once = Icon::line("", "M3 5L21 20").rasterize(31);
        assert!(TWICE.rasterize(31).iter().zip(&once).all(|(two, one)| two >= one));
    }

    #[test]
    fn lines_have_the_width_that_was_asked_for() {
        const THICK: &[Layer] = &[Layer::line("M4 12H20").width(4.0)];
        let px = Icon::layers("Thick", THICK).rasterize(24);
        let column: u32 = (0..24).map(|y| u32::from(px[y * 24 + 12])).sum();
        assert!((column as f32 / 255.0 - 4.0).abs() < 0.1, "{column}");
    }

    #[test]
    fn every_icon_draws_inside_its_square() {
        for icon in Icon::ALL {
            let side = 48;
            let px = icon.rasterize(side);
            let covered = px.iter().filter(|v| **v > 128).count();
            assert!(covered > 40 && covered < 1800, "{icon:?} covers {covered}");
            let at = |x: u32, y: u32| px[(y * side + x) as usize];
            for i in 0..side {
                let edge = at(i, 0).max(at(i, side - 1)).max(at(0, i)).max(at(side - 1, i));
                assert_eq!(edge, 0, "{icon:?} touches the edge");
            }
            assert!(!icon.label().is_empty());
        }
    }

    #[test]
    fn an_own_icon_is_drawn_like_a_built_in_one() {
        const PLUS: Icon = Icon::line("More of it", "M12 5V19M5 12H19");
        assert_eq!(PLUS.rasterize(40), Icon::Plus.rasterize(40));
        assert_eq!(PLUS.label(), "More of it");
        let stop = Icon::solid("Halt", path(Icon::Stop));
        assert_eq!(stop.rasterize(40), Icon::Stop.rasterize(40));
        assert_ne!(PLUS, Icon::Plus);
        assert_ne!(PLUS, Icon::solid("More of it", "M12 5V19M5 12H19"));
        assert!(!Icon::ALL.contains(&PLUS));
    }

    #[test]
    fn mistakes_in_a_path_are_found() {
        for icon in Icon::ALL {
            assert!(is_path(path(*icon)), "{icon:?}");
        }
        for good in ["", " M5,5 l3 3 z ", "m5 5-2 2", "M4 4a2 2 0 1 1 3 3", "M1 1\n2 2"] {
            assert!(is_path(good), "{good}");
        }
        for bad in ["M5", "M5 5L", "M5 5L7", "M5 5 X", "5 5", "M5 5Lx 7", "M5 5H1e", "ถ", "<path>"]
        {
            assert!(!is_path(bad), "{bad}");
        }
    }

    #[test]
    fn a_path_far_outside_of_the_grid_does_no_harm() {
        for path in ["M-9999999 5H9999999", "M5 5L99999999999 99999999999Z", "M12 12h0", ""] {
            for icon in [Icon::line("Far", path), Icon::solid("Far", path)] {
                assert_eq!(icon.rasterize(1024).len(), 1024 * 1024);
            }
        }
        const ODD: Icon = Icon::layers(
            "Odd widths",
            &[
                Layer::line("M4 4H20").width(0.0),
                Layer::line("M4 4H20").width(-3.0),
                Layer::line("M4 4H20").width(f32::NAN),
                Layer::line("M-999 4H999").width(f32::INFINITY),
            ],
        );
        assert!(ODD.rasterize(1024).iter().all(|v| *v == 255), "the last one covers everything");
    }
}
