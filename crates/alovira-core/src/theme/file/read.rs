//! What the words in the file of a theme mean.

use toml::{Table, Value};

use super::ThemeError;
use crate::color::Color;
use crate::finish::{Finish, Shadow};
use crate::geometry::{CornerShape, vec2};
use crate::theme::{FieldForm, Part, PartLook, Style, Theme};

type Result<T> = std::result::Result<T, ThemeError>;

pub(super) fn read(mut theme: Theme, text: &str) -> Result<Theme> {
    let table: Table = text.parse().map_err(|e: toml::de::Error| {
        let place = e.span().map(|s| {
            let before = text.get(..s.start).unwrap_or("");
            format!("line {}", before.matches('\n').count() + 1)
        });
        ThemeError::new(place.unwrap_or_default(), e.message())
    })?;
    // The others change what the style says, wherever it stands.
    if let Some(name) = table.get("style") {
        let name = string("style", name)?;
        let style = Style::ALL.iter().find(|s| s.name.eq_ignore_ascii_case(name));
        let style = style.ok_or_else(|| {
            let known: Vec<_> = Style::ALL.iter().map(|s| s.name).collect();
            ThemeError::new(
                "style",
                format!("no style is called {name}, only {}", known.join(", ")),
            )
        })?;
        theme = theme.styled(style);
    }
    // A part is made of what `controls` and `panels` say.
    for (key, value) in
        table.iter().filter(|(key, _)| *key != "parts").chain(table.get_key_value("parts"))
    {
        set(&mut theme, key, value)?;
    }
    Ok(theme)
}

fn set(t: &mut Theme, key: &str, v: &Value) -> Result<()> {
    match key {
        "style" => {}
        "dark" => t.dark = truth(key, v)?,
        "accent" => t.accent = color(key, v)?,
        "info" => t.info = color(key, v)?,
        "success" => t.success = color(key, v)?,
        "warning" => t.warning = color(key, v)?,
        "danger" => t.danger = color(key, v)?,
        "background" => t.background = Some(colors(key, v)?),
        "ink" => t.ink = Some(colors(key, v)?),
        "roundness" => t.roundness = number(key, v, (0.0, 4.0))?,
        "pill_roundness" => t.pill_roundness = number(key, v, (0.0, 1.0))?,
        "corners" => t.corner_shape = corners(key, v)?,
        "density" => t.density = number(key, v, (0.5, 2.0))?,
        "font" => t.font = Some(string(key, v)?.to_owned()),
        "mono_font" => t.mono_font = Some(string(key, v)?.to_owned()),
        "title_font" => t.title_font = Some(string(key, v)?.to_owned()),
        "control_height" => t.control_height = number(key, v, (16.0, 96.0))?,
        "spacing" => t.spacing = number(key, v, (0.0, 96.0))?,
        "body_size" => t.body_size = number(key, v, (6.0, 60.0))?,
        "caption_size" => t.caption_size = number(key, v, (6.0, 60.0))?,
        "title_size" => t.title_size = number(key, v, (6.0, 120.0))?,
        "line_height" => t.line_height = number(key, v, (0.8, 4.0))?,
        "motion_speed" => t.motion_speed = number(key, v, (0.1, 10.0))?,
        "motion_bounce" => t.motion_bounce = number(key, v, (0.0, 4.0))?,
        "glass_tint" => t.glass_tint = number(key, v, (0.0, 1.0))?,
        "fields" => {
            t.fields = match string(key, v)?.to_ascii_lowercase().as_str() {
                "box" => FieldForm::Box,
                "line" => FieldForm::Line,
                other => return Err(unknown(key, other, "box or line")),
            };
        }
        "controls" => {
            let finish = finish(key, v, t.regular.finish)?;
            (t.regular.finish, t.clear.finish) = (finish, finish);
            t.lens.finish = finish.of_lens();
        }
        "panels" => t.thick.finish = finish(key, v, t.thick.finish)?,
        "parts" => {
            for (name, v) in table(key, v)? {
                let place = format!("{key}.{name}");
                let part = match name.as_str() {
                    "button" => Part::Button,
                    "card" => Part::Card,
                    "field" => Part::Field,
                    "menu" => Part::Menu,
                    "window" => Part::Window,
                    _ => return Err(unknown(key, name, "button, card, field, menu or window")),
                };
                let look = look(&place, v, t.material_of(part).finish, t.parts.look(part))?;
                t.parts = t.parts.with(part, look);
            }
        }
        "colors" => {
            for (name, v) in table(key, v)? {
                let [light, dark] = colors(&format!("{key}.{name}"), v)?;
                t.set_color(name, light, dark);
            }
        }
        "numbers" => {
            for (name, v) in table(key, v)? {
                t.set_number(name, number(&format!("{key}.{name}"), v, (f32::MIN, f32::MAX))?);
            }
        }
        _ => return Err(ThemeError::new(key, "a theme has nothing of this name")),
    }
    Ok(())
}

fn look(place: &str, v: &Value, usual: Finish, mut look: PartLook) -> Result<PartLook> {
    let (mut width, mut line) = (None, None);
    for (key, v) in table(place, v)? {
        let place = format!("{place}.{key}");
        match key.as_str() {
            "roundness" => look.roundness = Some(number(&place, v, (0.0, 4.0))?),
            "corners" => look.corner_shape = Some(corners(&place, v)?),
            "finish" => look.finish = Some(finish(&place, v, usual)?),
            "border" => width = Some(number(&place, v, (0.0, 12.0))?),
            "border_color" => line = Some(colors(&place, v)?),
            _ => {
                let known = "finish, roundness, corners, border or border_color";
                return Err(unknown(&place, key, known));
            }
        }
    }
    if width.is_some() || line.is_some() {
        // What is not said comes from what it is made of.
        let f = look.finish.unwrap_or(usual);
        let grown = if f.border > 0.0 { f.border } else { 1.0 };
        look.border = Some((width.unwrap_or(grown), line.unwrap_or(f.border_colors)));
    }
    Ok(look)
}

fn corners(place: &str, v: &Value) -> Result<CornerShape> {
    Ok(match string(place, v)?.to_ascii_lowercase().as_str() {
        "smooth" => CornerShape::Smooth,
        "round" => CornerShape::Round,
        "cut" => CornerShape::Cut,
        "scoop" => CornerShape::Scoop,
        other => return Err(unknown(place, other, "smooth, round, cut or scoop")),
    })
}

/// The name of a finish, or a table with the colors of something flat.
fn finish(place: &str, v: &Value, usual: Finish) -> Result<Finish> {
    if let Value::String(name) = v {
        let found = Finish::ALL.iter().find(|f| f.0.eq_ignore_ascii_case(name));
        return found.map(|f| f.1).ok_or_else(|| {
            let known: Vec<_> = Finish::ALL.iter().map(|f| f.0).collect();
            unknown(place, name, &known.join(", "))
        });
    }
    let mut f = if usual.flat { usual } else { Finish::flat(Color::WHITE, Color::gray(0.15)) };
    for (key, v) in table(place, v)? {
        let place = format!("{place}.{key}");
        match key.as_str() {
            "color" => [f.light, f.dark] = colors(&place, v)?,
            "border" => f.border = number(&place, v, (0.0, 12.0))?,
            "border_color" => f.border_colors = colors(&place, v)?,
            "shadow" => f.shadows = [Shadow::NONE, shadow(&place, v)?],
            _ => return Err(unknown(&place, key, "color, border, border_color or shadow")),
        }
    }
    Ok(f)
}

fn shadow(place: &str, v: &Value) -> Result<Shadow> {
    let (mut x, mut y, mut radius) = (0.0, 2.0, 0.0);
    let mut color = [Color::BLACK.alpha(0.2), Color::BLACK.alpha(0.5)];
    for (key, v) in table(place, v)? {
        let place = format!("{place}.{key}");
        match key.as_str() {
            "x" => x = number(&place, v, (-60.0, 60.0))?,
            "y" => y = number(&place, v, (-60.0, 60.0))?,
            "radius" => radius = number(&place, v, (0.0, 120.0))?,
            "color" => color = colors(&place, v)?,
            _ => return Err(unknown(&place, key, "x, y, radius or color")),
        }
    }
    Ok(Shadow::new(vec2(x, y), radius, color))
}

fn unknown(place: &str, name: &str, known: &str) -> ThemeError {
    ThemeError::new(place, format!("{name} is unknown, use {known}"))
}

fn table<'a>(place: &str, v: &'a Value) -> Result<&'a Table> {
    v.as_table().ok_or_else(|| ThemeError::new(place, "a table is needed"))
}

fn string<'a>(place: &str, v: &'a Value) -> Result<&'a str> {
    v.as_str().ok_or_else(|| ThemeError::new(place, "a text is needed"))
}

fn truth(place: &str, v: &Value) -> Result<bool> {
    v.as_bool().ok_or_else(|| ThemeError::new(place, "true or false is needed"))
}

fn number(place: &str, v: &Value, (least, most): (f32, f32)) -> Result<f32> {
    let n = v.as_float().or(v.as_integer().map(|i| i as f64)).map(|n| n as f32);
    let n = n.ok_or_else(|| ThemeError::new(place, "a number is needed"))?;
    if (least..=most).contains(&n) && n.is_finite() {
        return Ok(n);
    }
    Err(ThemeError::new(place, format!("{n} is not from {least} to {most}")))
}

/// One color for both, or one for light and one for dark.
fn colors(place: &str, v: &Value) -> Result<[Color; 2]> {
    match v.as_array().map(Vec::as_slice) {
        Some([light, dark]) => Ok([color(place, light)?, color(place, dark)?]),
        Some(_) => Err(ThemeError::new(place, "two colors are needed, for light and for dark")),
        None => color(place, v).map(|c| [c, c]),
    }
}

/// A color such as `#7A3BFF`, or `#7A3BFF80` with its opacity.
fn color(place: &str, v: &Value) -> Result<Color> {
    let wrong = || ThemeError::new(place, "a color such as \"#7A3BFF\" is needed");
    let digits = v.as_str().and_then(|s| s.strip_prefix('#')).ok_or_else(wrong)?;
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(wrong());
    }
    let n = u32::from_str_radix(digits, 16).map_err(|_| wrong())?;
    match digits.len() {
        3 => {
            let twice = |shift: u32| ((n >> shift) & 0xF) * 0x11;
            Ok(Color::hex(twice(8) << 16 | twice(4) << 8 | twice(0)))
        }
        6 => Ok(Color::hex(n)),
        8 => Ok(Color::hex(n >> 8).alpha((n & 0xFF) as f32 / 255.0)),
        _ => Err(wrong()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Corners;

    fn wrong(text: &str) -> String {
        Theme::from_toml(text).expect_err(text).to_string()
    }

    #[test]
    fn an_empty_file_changes_nothing() {
        assert_eq!(Theme::from_toml(""), Ok(Theme::default()));
        assert_eq!(Theme::from_toml("# nothing"), Ok(Theme::default()));
    }

    #[test]
    fn what_is_held_follows_the_controls_as_in_a_style() {
        for (style, controls) in [("Flat", "Glass"), ("Flat", "Paper"), ("Glass", "Rubber")] {
            let t = format!("style = \"{style}\"\ncontrols = \"{controls}\"");
            let t = Theme::from_toml(&t).expect("it is fine");
            assert_eq!(t.lens.finish, Finish::GLASS, "{controls} on {style}");
        }
        let t = Theme::from_toml("style = \"Flat\"").expect("it is fine");
        assert!(t.lens.finish.flat);
    }

    #[test]
    fn a_file_can_say_everything() {
        let t = Theme::from_toml(
            r##"
            accent = "#F0A"
            roundness = 1
            style = "bold"
            fields = "line"
            density = 0.8
            corners = "cut"
            font = "Georgia"
            [controls]
            color = ["#FFFFFF", "#10203080"]
            border = 3
            shadow = { x = 4, y = 4, color = "#000" }
            [parts.menu]
            finish = "Paper"
            corners = "scoop"
            border_color = "#C59B3A"
            [parts.card]
            roundness = 0
            finish = { border = 0 }
            [colors]
            paid = "#00FF00"
            [numbers]
            side = 180
            "##,
        )
        .expect("it is right");
        // The style is applied first, although it stands below.
        assert_eq!((t.accent, t.roundness), (Color::hex(0xFF00AA), 1.0));
        assert_eq!((t.fields, t.density), (FieldForm::Line, 0.8));
        let f = t.regular.finish;
        assert!(f.flat && f.border == 3.0 && f.shadows[1].offset == vec2(4.0, 4.0));
        assert!((f.dark.a - 128.0 / 255.0).abs() < 1e-6);
        let gold = Color::hex(0xC59B3A);
        assert_eq!(t.material_of(Part::Menu).finish, Finish::PAPER.bordered(1.0, gold, gold));
        let size = vec2(99.0, 99.0);
        assert_eq!(t.corners_of(Part::Menu, 8.0, size), Corners::Scoop(8.0));
        assert_eq!(t.corners_of(Part::Button, 8.0, size), Corners::Cut(8.0));
        let card = t.material_of(Part::Card).finish;
        assert_eq!((card.border, card.light), (0.0, Color::WHITE), "the rest is as elsewhere");
        assert!(t.own.color_names().eq(["paid"]) && t.own.number_names().eq(["side"]));
    }

    #[test]
    fn a_slip_is_told() {
        assert!(wrong("acent = \"#FFF\"").starts_with("acent: "));
        assert!(wrong("accent = \"red\"").contains("#7A3BFF"));
        assert!(wrong("accent = \"#+12345\"").contains("#7A3BFF"));
        assert!(wrong("accent = \"#ก\"").contains("#7A3BFF"));
        assert!(wrong("ink = [\"#FFF\"]").contains("two colors"));
        assert!(wrong("style = \"Glas\"").contains("Glass, Flat"));
        assert!(wrong("corners = \"oval\"").contains("smooth, round, cut or scoop"));
        assert!(wrong("density = 9").contains("0.5 to 2"));
        assert!(wrong("density = nan").contains("NaN"));
        assert!(wrong("density = \"x\"").contains("a number"));
        assert!(wrong("dark = 1").contains("true or false"));
        assert!(wrong("[parts.crad]\nroundness = 1").contains("crad is unknown"));
        assert!(wrong("[parts.card]\nround = 1").contains("parts.card.round"));
        assert!(wrong("[controls]\nshadow = 4").contains("a table"));
        assert!(wrong("[numbers]\nside = \"a\"").starts_with("numbers.side"));
        assert!(wrong("dark = true\naccent =").starts_with("line 2"));
    }
}
