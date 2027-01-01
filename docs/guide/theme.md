# Look and theme

[The guide](README.md) ·
[Styles](#styles) ·
[One theme for a whole project](#one-theme-for-a-whole-project) ·
[Corners and lines](#corners-and-lines) ·
[Theme files](#theme-files) ·
[Words](#words) ·
[From right to left](#from-right-to-left) ·
[Materials](#materials) ·
[Other materials](#other-materials)

`Theme` holds the colors, sizes and glass of the whole window. Set it at the start with
`App::theme`, or change `ui.ctx.theme` at any time. On Windows the window appears before its first
frame is ready, light or dark like the theme from `App::theme`:

```rust,no_run
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    let mut theme = Theme::dark();
    theme.accent = Color::hex(0x0F9A6C);
    theme.body_size = 15.0;
    App::new("Green").theme(theme).run(|ui| {
        let mut dark = ui.ctx.theme.dark;
        if ui.toggle("Dark", &mut dark).changed() {
            ui.ctx.theme.dark = dark;
            ui.surface = ui.ctx.theme.content();
        }
    })
}
```

With `App::follow_system_theme` the window is light or dark like the system, and changes with it, on
Windows, macOS, Android and iOS, and in browsers. `ui.ctx.system_dark` tells what the system has, for a
setting with three choices.

The window behind everything turns light or dark with the theme. Set `ui.ctx.clear` for a color of
your own.

| Field | |
|---|---|
| `dark` `accent` | Light or dark, and the color of main buttons, links and the focus |
| `info` `success` `warning` `danger` | The colors of messages, of switches that are on and of what deletes something |
| `roundness` `pill_roundness` | How large corners are, and those of pills such as switches. 1 is the usual, 0 is square |
| `corner_shape` `parts` | How corners are made, and how kinds of widgets look, see [Corners and lines](#corners-and-lines) |
| `density` `background` | How much room there is inside of widgets, and the color of the window |
| `font` `mono_font` `title_font` | Names of installed fonts, or of those from `ui.ctx.text.add_font`, for text, for code and for headings |
| `fallback_fonts` | Fonts for characters that those lack, in their order, such as one for Thai |
| `line_height` | Height of a line as a multiple of its size |
| `breakpoints` | From which width a region is medium or wide, see [Layouts that adapt](basics.md#layouts-that-adapt) |
| `words` | What widgets say by themselves, see [Words](#words) |
| `glass_tint` | From 0, the clearest, to 1, fully tinted |
| `adaptive` | Small glass turns light or dark with its backdrop |
| `control_height` `spacing` `body_size` `caption_size` `title_size` | Sizes |
| `regular` `clear` `thick` `lens` | The materials of controls, of controls over photos, of panels, and of lifted thumbs |
| `motion_speed` `motion_bounce` | How fast everything moves and how much it overshoots. 1 is the usual, see [Motion](motion.md#motion) |
| `reduce_motion` `reduce_transparency` | For people who need a calmer or clearer picture |
| `increase_contrast` | Stronger text, lines and edges. Own widgets follow when they take their colors from `ui.surface` |

```rust
use alovira::prelude::*;

fn own_look() -> Theme {
    let mut theme = Theme::default();
    theme.accent = Color::hex(0xB4552D);
    theme.success = Color::hex(0x5E7F3A);
    theme.roundness = 0.25;
    theme.font = Some("Georgia".into());
    theme
}
```

A font that is not installed changes nothing. Characters it does not have come from `fallback_fonts`, and
after those from any font that has them. `ui.ctx.text.families()` lists the fonts there are, and
`has_family` tells about one.

## Styles

A `Style` changes the whole look at once: `GLASS`, `FLAT`, `COMPACT`, `BOLD`, `SOFT`, `EDITORIAL` or `TERMINAL`. What
belongs to the user stays, such as light or dark and the language:

```rust
use alovira::prelude::*;

fn tools() -> Theme {
    Theme::dark().styled(&Style::COMPACT)
}
```

## One theme for a whole project

Put the theme into one function, or into a crate that all your programs share. It says how each kind of widget
looks, and holds colors and numbers of your own:

```rust
use alovira::prelude::*;

pub const PAID: OwnColor = OwnColor::new("paid", Color::hex(0x1B7F4B), Color::hex(0x6FDDA5));

pub fn house_theme() -> Theme {
    let mut theme = Theme::default().styled(&Style::FLAT);
    theme.accent = Color::hex(0x7A3BFF);
    // Cards are square, and menus stay made of glass.
    theme.parts = Parts::USUAL
        .with(Part::Card, PartLook::USUAL.round(0.0))
        .with(Part::Menu, PartLook::USUAL.made_of(Finish::GLASS));
    theme
}

fn bill(ui: &mut Ui) {
    let (style, color) = (ui.ctx.theme.body(), ui.ctx.theme.color(&PAID));
    ui.text("Paid", &style, color);
}

// In a test of your program:
assert!(house_theme().check().is_empty(), "something is hard to read");
```

## Corners and lines

`roundness` says how large corners are, and `corner_shape` how they are made: `Smooth`, `Round`, `Cut` or `Scoop`.
`bordered` puts a line around everything, glass too. Both can be said for one kind of widget:

```rust
use alovira::prelude::*;

fn ticket() -> Theme {
    let gold = Color::hex(0xC59B3A);
    let mut theme = Theme::default().bordered(1.5, gold, gold);
    theme.corner_shape = CornerShape::Cut;
    let scooped = PartLook::USUAL.corners(CornerShape::Scoop).bordered(0.0, gold, gold);
    theme.parts = Parts::USUAL.with(Part::Card, scooped);
    theme
}

fn tag(ui: &mut Ui) {
    // One shape with its own corners: top left, top right, bottom right, bottom left.
    let place = ui.allocate(vec2(120.0, 40.0));
    ui.painter().fill(place, Corners::Each([16.0, 4.0, 16.0, 4.0]), Color::TEAL);
}
```

## Theme files

With the feature `theme-files` a theme can be a TOML file. `ThemeFile::follow` reads it again whenever it changes,
while the program runs:

```toml
style = "Flat"
accent = "#7A3BFF"
background = ["#F7F5FF", "#15121F"]  # light, dark
corners = "cut"                      # smooth, round, cut or scoop

[parts.card]
roundness = 0.0
border = 1.0
border_color = "#C59B3A"

[colors]
paid = ["#1B7F4B", "#6FDDA5"]
```

`Theme::from_toml` reads the text of one. A name that means nothing is an error that says where it is.

## Words

Some widgets have texts of their own, such as "Search" in a menu with many options, "Nothing here" in an
empty table, the months of a calendar, and the names of buttons with only an icon, which screen readers
say. They are English, or Thai with `Words::THAI`. For another language change those you need:

```rust
use alovira::prelude::*;

static GERMAN: Words = {
    let mut words = Words::ENGLISH;
    words.search = "Suchen";
    words.close = "Schließen";
    words
};

fn speak_german(ui: &mut Ui) {
    ui.ctx.theme.words = &GERMAN;
}
```

### From right to left

Arabic, Hebrew and some other languages are read from the right. One field of the theme turns the whole window around,
and no page has to change for it:

```rust
use alovira::prelude::*;

fn speak_arabic(ui: &mut Ui) {
    ui.ctx.theme.right_to_left = true;
}
```

The first thing in a row is at the right then, sliders and progress grow to the left, the arrows of a page point the
other way, and so do the arrow keys. Places that a widget tells are still counted from the side where reading
starts, so `rect.min` is the corner at the right, and your own widgets are turned around as well.

Text, pictures and icons look as usual. So do widgets that are the same everywhere: charts, maps, code, canvases,
players, codes, clocks and number pads. For such a part of your own there is `ui.left_to_right(|ui| …)`, and
`ui.ctx.is_mirrored()` tells a widget that paints whether it is turned around.

## Materials

A `Material` describes glass. Start from a preset and change what you need. The studio in the
[showcase](showcase.md#showcase) has a slider for nearly every field:

```rust
use alovira::prelude::*;

const ICE: Material = {
    let mut ice = Material::CLEAR;
    ice.blur = 1.5;
    ice.refraction = 30.0;
    ice
};

fn card(ui: &mut Ui) {
    ui.glass_card(ICE, |ui| ui.strong("Cold"));
}
```

## Other materials

A `Finish` turns glass into something else: `PAPER`, `RUBBER`, `ACRYLIC`, `HOLOGRAM`, `CERAMIC` or
`FABRIC`. Shapes, shadows and motion stay, and labels are readable on all of them in light and
dark:

![The same settings made of six materials](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/materials.png)

```rust
use alovira::prelude::*;

// Your own: start from a preset, or from a color with `Finish::plain`.
const MINT: Finish = Finish::CERAMIC.colored(Color::rgb(0.80, 0.94, 0.88), Color::rgb(0.06, 0.17, 0.14));

fn made_of(ui: &mut Ui) {
    // Everything in here, and what opens above it.
    ui.made_of(Finish::PAPER, |ui| {
        ui.button("Paper");
    });
    // One surface.
    ui.glass_card(Material::REGULAR.made_of(MINT), |ui| ui.strong("Mint"));
}
```

For the whole window, use `Theme::dark().made_of(Finish::FABRIC)`. Most of them take less time to
draw than glass. Acrylic takes more, because it still lets some light through.
