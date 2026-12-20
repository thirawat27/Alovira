//! Built in icons, drawn for Alovira on a 24 by 24 grid.

use zeno::{Cap, Fill, Format, Join, Mask, Stroke, Transform};

macro_rules! icons {
    ($($name:ident $label:literal $style:ident $path:literal)*) => {
        /// A built in vector icon.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[allow(missing_docs)]
        pub enum Icon { $($name,)* }

        impl Icon {
            /// Every icon.
            pub const ALL: &[Self] = &[$(Self::$name,)*];

            /// Name in plain words, read by screen readers.
            pub const fn label(self) -> &'static str {
                match self { $(Self::$name => $label,)* }
            }

            const fn shape(self) -> (Style, &'static str) {
                match self { $(Self::$name => (Style::$style, $path),)* }
            }
        }
    };
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Line,
    Solid,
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
    Layers "Layers" Line "M12 3.5L21 8.2L12 13L3 8.2ZM3 12.3L12 17L21 12.3M3 16.3L12 21L21 16.3"
    Window "Window" Line "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"
    Maximize "Maximize" Line "M7 5H17Q19 5 19 7V17Q19 19 17 19H7Q5 19 5 17V7Q5 5 7 5Z"
    Pin "Keep on top" Line "M14 3.5L20.5 10M15.5 5L11 9.5L6 10.5L13.5 18L14.5 13L19 8.5M9.5 14.5L4 20"
    Sidebar "Sidebar" Line "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM9.5 4.5V19.5"
    Keyboard "Keyboard" Line "M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6ZM6.5 10H6.6M10.2 10H10.3M13.8 10H13.9M17.4 10H17.5M8 14.2H16"
    Palette "Appearance" Line "M12 3C6.9 3 3 6.9 3 12S6.9 21 12 21C13.7 21 14.3 19.8 13.7 18.5C13 17 14 15.5 15.7 15.5H18C19.8 15.5 21 14.2 21 12C21 6.9 17.1 3 12 3ZM7.3 12.5H7.4M9 8H9.1M14 7.2H14.1M17.2 10.8H17.3"
    Drop "Drop" Solid "M12 2.6C12 2.6 5 10.2 5 14.7A7 7 0 0 0 19 14.7C19 10.2 12 2.6 12 2.6Z"
    Leaf "Leaf" Line "M5 19C4 10 9 4.5 20 4C20.5 14 15.5 20 7.5 17.5M4 21C6 16 9.5 12 14.5 9.5"
    Bell "Notifications" Line "M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"
    Trash "Delete" Line "M4 6.5H20M9 6.5V5Q9 3.5 10.5 3.5H13.5Q15 3.5 15 5V6.5M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5M10 10.5V16.5M14 10.5V16.5"
    Share "Share" Line "M12 15V3.5M8 7L12 3.5L16 7M8.5 10.5H7Q5 10.5 5 12.5V18.5Q5 20.5 7 20.5H17Q19 20.5 19 18.5V12.5Q19 10.5 17 10.5H15.5"
    Copy "Copy" Line "M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5M5.5 15.5Q3.5 15.5 3.5 13.5V6Q3.5 3.5 6 3.5H13.5Q15.5 3.5 15.5 5.5"
    Pencil "Edit" Line "M4 20L5 15.5L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L8.5 19ZM14 6.5L17.5 10"
    Download "Download" Line "M12 3.5V15M7.5 10.8L12 15.2L16.5 10.8M4.5 20H19.5"
    Refresh "Refresh" Line "M19.5 12A7.5 7.5 0 1 1 17 6.4L19.5 8.8M19.5 4V8.8H14.7"
    Link "Link" Line "M10 14A4.2 4.2 0 0 0 16 14L19.4 10.6A4.2 4.2 0 0 0 13.4 4.6L12 6M14 10A4.2 4.2 0 0 0 8 10L4.6 13.4A4.2 4.2 0 0 0 10.6 19.4L12 18"
    Folder "Folder" Line "M3 7Q3 5 5 5H8.8L11 7.5H19Q21 7.5 21 9.5V17Q21 19 19 19H5Q3 19 3 17Z"
    Document "Document" Line "M7 3H13.5L19 8.5V19Q19 21 17 21H7Q5 21 5 19V5Q5 3 7 3ZM13.5 3V8.5H19"
    Mail "Mail" Line "M5 5.5H19Q21.5 5.5 21.5 8V16Q21.5 18.5 19 18.5H5Q2.5 18.5 2.5 16V8Q2.5 5.5 5 5.5ZM3.5 7.5L12 13.5L20.5 7.5"
    Chat "Messages" Line "M12 4C6.8 4 3 7.3 3 11.5C3 14 4.3 16 6.2 17.3L5.5 21L9.6 18.8Q10.8 19 12 19C17.2 19 21 15.7 21 11.5S17.2 4 12 4Z"
    Phone "Phone" Line "M6.5 3.5H9L10.8 8L8.5 9.8Q10.3 13.7 14.2 15.5L16 13.2L20.5 15V17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"
    User "Person" Solid "M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"
    Calendar "Calendar" Line "M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"
    Clock "Time" Line "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 7V12L15.5 14"
    Star "Star" Solid "M12 2.8L14.8 8.7L21.2 9.5L16.5 14L17.7 20.4L12 17.3L6.3 20.4L7.5 14L2.8 9.5L9.2 8.7Z"
    Heart "Favorite" Solid "M12 20.6C5.5 16.4 2.6 12.9 2.6 9C2.6 6 4.8 3.9 7.5 3.9C9.4 3.9 11 4.8 12 6.4C13 4.8 14.6 3.9 16.5 3.9C19.2 3.9 21.4 6 21.4 9C21.4 12.9 18.5 16.4 12 20.6Z"
    Bookmark "Bookmark" Line "M7.5 3.5H16.5Q18 3.5 18 5V20.5L12 16L6 20.5V5Q6 3.5 7.5 3.5Z"
    Photo "Photo" Line "M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM3.5 17L9 11.5L13.5 16L16 13.5L20.5 18M14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8Z"
    Camera "Camera" Line "M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5ZM8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z"
    Microphone "Microphone" Line "M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3ZM5.5 11.5C5.5 15.3 8.3 18 12 18S18.5 15.3 18.5 11.5M12 18V21"
    Music "Music" Line "M9 17.5V5.5L19.5 3.5V15.5M4 17.5A2.5 2.5 0 1 0 9 17.5A2.5 2.5 0 1 0 4 17.5ZM14.5 15.5A2.5 2.5 0 1 0 19.5 15.5A2.5 2.5 0 1 0 14.5 15.5Z"
    Play "Play" Solid "M7 4.6Q7 2.9 8.5 3.8L20 10.8Q21.6 12 20 13.2L8.5 20.2Q7 21.1 7 19.4Z"
    Pause "Pause" Solid "M7 4H8.6Q10 4 10 5.4V18.6Q10 20 8.6 20H7Q5.6 20 5.6 18.6V5.4Q5.6 4 7 4ZM15.4 4H17Q18.4 4 18.4 5.4V18.6Q18.4 20 17 20H15.4Q14 20 14 18.6V5.4Q14 4 15.4 4Z"
    Forward "Forward" Solid "M2.5 6.6Q2.5 5.3 3.6 6L11.5 11V6.6Q11.5 5.3 12.6 6L21 11.3Q22 12 21 12.7L12.6 18Q11.5 18.7 11.5 17.4V13L3.6 18Q2.5 18.7 2.5 17.4Z"
    Backward "Backward" Solid "M21.5 6.6Q21.5 5.3 20.4 6L12.5 11V6.6Q12.5 5.3 11.4 6L3 11.3Q2 12 3 12.7L11.4 18Q12.5 18.7 12.5 17.4V13L20.4 18Q21.5 18.7 21.5 17.4Z"
    Speaker "Volume" Line "M3.5 9.5V14.5H7L12 18.5V5.5L7 9.5ZM15.5 9Q17.5 12 15.5 15M18.3 6.5Q22 12 18.3 17.5"
    Sun "Light" Line "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12ZM12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7"
    Moon "Dark" Solid "M20.5 14.8A9 9 0 1 1 9.2 3.5A7.4 7.4 0 0 0 20.5 14.8Z"
    Cloud "Cloud" Line "M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"
    Bolt "Power" Solid "M13.5 2.5L5 13.4H11L10 21.5L19 10.2H13Z"
    Wifi "Wi-Fi" Line "M3 9.5Q12 1.8 21 9.5M6.3 13.2Q12 8.2 17.7 13.2M9.4 16.7Q12 14.6 14.6 16.7M12 19.8H12.1"
    Bluetooth "Bluetooth" Line "M7 7.5L17 16.5L12 21V3L17 7.5L7 16.5"
    Airplane "Airplane mode" Solid "M12 2Q13.6 2 13.6 4.5V9.2L21.5 14V16L13.6 13.7V18.3L16 20.2V21.8L12 20.7L8 21.8V20.2L10.4 18.3V13.7L2.5 16V14L10.4 9.2V4.5Q10.4 2 12 2Z"
    Location "Location" Line "M12 21.5C12 21.5 5 14.8 5 9.8A7 7 0 0 1 19 9.8C19 14.8 12 21.5 12 21.5ZM9.5 9.8A2.5 2.5 0 1 0 14.5 9.8A2.5 2.5 0 1 0 9.5 9.8Z"
    Eye "Visible" Line "M2.5 12Q6.5 5.5 12 5.5T21.5 12Q17.5 18.5 12 18.5T2.5 12ZM9.2 12A2.8 2.8 0 1 0 14.8 12A2.8 2.8 0 1 0 9.2 12Z"
    Lock "Locked" Line "M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7.5A4 4 0 0 1 16 7.5V10.5"
    Info "Information" Line "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 11V16.5M12 7.6H12.1"
    Warning "Warning" Line "M12 3.5L21.5 20H2.5ZM12 10V14.5M12 17.2H12.1"
    Code "Code" Line "M8 7L3 12L8 17M16 7L21 12L16 17M13.7 4.5L10.3 19.5"
    Cart "Cart" Line "M2.5 4H5L7.5 15.5H18L20.5 7.5H5.8M8 19.5H8.1M17 19.5H17.1"
}

impl Icon {
    /// Draws the icon into a square of coverage values with `side` pixels per side.
    pub fn rasterize(self, side: u32) -> Vec<u8> {
        let side = side.clamp(1, 1024);
        let scale = side as f32 / 24.0;
        let mut pixels = vec![0; (side * side) as usize];
        let (style, path) = self.shape();
        let mut line = Stroke::new(1.9);
        line.cap(Cap::Round).join(Join::Round);
        let mut mask = Mask::new(path);
        match style {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
