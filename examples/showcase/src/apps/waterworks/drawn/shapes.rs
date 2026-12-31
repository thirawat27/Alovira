//! Reads the shapes of a map from the format of Mapbox: <https://github.com/mapbox/vector-tile-spec>.

use alovira::prelude::*;

/// Shapes of one kind, such as all water.
pub(super) struct Layer {
    pub(super) name: String,
    pub(super) shapes: Vec<Shape>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Point,
    Line,
    Area,
}

/// One shape with what is known about it.
pub(super) struct Shape {
    pub(super) kind: Kind,
    /// From 0 to 1 in the tile, and a little outside of it.
    pub(super) lines: Vec<Vec<Vec2>>,
    about: Vec<(String, Value)>,
}

#[derive(Clone)]
enum Value {
    Text(String),
    Number(i64),
}

impl Shape {
    /// Something known about it, or nothing.
    pub(super) fn text(&self, key: &str) -> &str {
        match self.about.iter().find(|a| a.0 == key) {
            Some((_, Value::Text(text))) => text,
            _ => "",
        }
    }

    /// A number known about it, or 0.
    pub(super) fn number(&self, key: &str) -> i64 {
        match self.about.iter().find(|a| a.0 == key) {
            Some((_, Value::Number(n))) => *n,
            _ => 0,
        }
    }
}

/// One field of a message.
enum Field<'a> {
    Number(u64),
    Bytes(&'a [u8]),
}

/// Reads a number of any length.
fn number(bytes: &mut &[u8]) -> Option<u64> {
    let mut all = 0;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = bytes.split_first()?;
        *bytes = rest;
        all |= u64::from(byte & 127) << shift;
        if byte < 128 {
            return Some(all);
        }
    }
    None
}

/// The fields of a message with their numbers, or `None` if it is broken.
fn fields(mut bytes: &[u8]) -> Option<Vec<(u64, Field<'_>)>> {
    let mut all = Vec::new();
    while !bytes.is_empty() {
        let key = number(&mut bytes)?;
        let length = match key & 7 {
            0 => {
                all.push((key >> 3, Field::Number(number(&mut bytes)?)));
                continue;
            }
            1 => 8,
            2 => usize::try_from(number(&mut bytes)?).ok()?,
            5 => 4,
            _ => return None,
        };
        let (field, rest) = bytes.split_at_checked(length)?;
        all.push((key >> 3, Field::Bytes(field)));
        bytes = rest;
    }
    Some(all)
}

fn numbers(mut bytes: &[u8]) -> Option<Vec<u64>> {
    let mut all = Vec::new();
    while !bytes.is_empty() {
        all.push(number(&mut bytes)?);
    }
    Some(all)
}

/// Even numbers go up from 0, odd ones down.
fn signed(n: u64) -> i64 {
    (n >> 1) as i64 ^ -((n & 1) as i64)
}

/// Reads all shapes of a tile, or `None` if it is broken.
pub(super) fn read(bytes: &[u8]) -> Option<Vec<Layer>> {
    let layers = fields(bytes)?.into_iter().filter_map(|field| match field {
        (3, Field::Bytes(b)) => Some(layer(b)),
        _ => None,
    });
    layers.collect()
}

fn layer(bytes: &[u8]) -> Option<Layer> {
    let (mut name, mut keys, mut values) = (String::new(), Vec::new(), Vec::new());
    let (mut shapes, mut extent) = (Vec::new(), 4096.0);
    for field in fields(bytes)? {
        match field {
            (1, Field::Bytes(b)) => name = String::from_utf8_lossy(b).into_owned(),
            (2, Field::Bytes(b)) => shapes.push(b),
            (3, Field::Bytes(b)) => keys.push(String::from_utf8_lossy(b).into_owned()),
            (4, Field::Bytes(b)) => values.push(value(b)?),
            (5, Field::Number(n)) => extent = n.max(1) as f32,
            _ => {}
        }
    }
    let shapes = shapes.into_iter().map(|b| shape(b, &keys, &values, extent));
    Some(Layer { name, shapes: shapes.collect::<Option<_>>()? })
}

fn value(bytes: &[u8]) -> Option<Value> {
    Some(match fields(bytes)?.into_iter().next() {
        Some((1, Field::Bytes(b))) => Value::Text(String::from_utf8_lossy(b).into_owned()),
        Some((6, Field::Number(n))) => Value::Number(signed(n)),
        Some((_, Field::Number(n))) => Value::Number(n as i64),
        // Broken numbers are not needed here.
        _ => Value::Number(0),
    })
}

fn shape(bytes: &[u8], keys: &[String], values: &[Value], extent: f32) -> Option<Shape> {
    let mut shape = Shape { kind: Kind::Point, lines: Vec::new(), about: Vec::new() };
    for field in fields(bytes)? {
        match field {
            (2, Field::Bytes(b)) => {
                for pair in numbers(b)?.as_chunks::<2>().0 {
                    let [key, value] = pair.map(|i| usize::try_from(i).unwrap_or(usize::MAX));
                    shape.about.push((keys.get(key)?.clone(), values.get(value)?.clone()));
                }
            }
            (3, Field::Number(2)) => shape.kind = Kind::Line,
            (3, Field::Number(3)) => shape.kind = Kind::Area,
            (4, Field::Bytes(b)) => shape.lines = lines(&numbers(b)?, extent)?,
            _ => {}
        }
    }
    Some(shape)
}

/// Follows the pen: 1 lifts it and moves, 2 draws, 7 closes a ring.
fn lines(orders: &[u64], extent: f32) -> Option<Vec<Vec<Vec2>>> {
    let (mut all, mut x, mut y) = (Vec::<Vec<Vec2>>::new(), 0_i64, 0_i64);
    let mut orders = orders.iter().copied();
    while let Some(order) = orders.next() {
        for _ in 0..order >> 3 {
            match order & 7 {
                order @ (1 | 2) => {
                    x = x.checked_add(signed(orders.next()?))?;
                    y = y.checked_add(signed(orders.next()?))?;
                    if order == 1 {
                        all.push(Vec::new());
                    }
                    all.last_mut()?.push(vec2(x as f32, y as f32) / extent);
                }
                // The areas are closed anyway. It has no numbers, so it could say so for years.
                7 => break,
                _ => return None,
            }
        }
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field with bytes in it.
    fn field(n: u8, bytes: &[u8]) -> Vec<u8> {
        [&[n << 3 | 2, bytes.len() as u8], bytes].concat()
    }

    fn a_lake() -> Vec<u8> {
        // Moves to 0, 0 and draws to 5, 0 and 5, 5, then closes.
        let geometry = [9, 0, 0, 18, 10, 0, 0, 10, 15];
        let shape = [field(2, &[0, 0, 1, 1]), vec![3 << 3, 3], field(4, &geometry)].concat();
        let parts = [
            field(1, b"water"),
            field(2, &shape),
            field(3, b"class"),
            field(3, b"rank"),
            field(4, &field(1, b"lake")),
            field(4, &[4 << 3, 7]),
            vec![5 << 3, 10],
        ];
        field(3, &parts.concat())
    }

    #[test]
    fn a_shape_is_read_with_what_is_known_about_it() {
        let layers = read(&a_lake()).expect("it is whole");
        let lake = &layers[0].shapes[0];
        assert_eq!((layers[0].name.as_str(), lake.text("class")), ("water", "lake"));
        assert_eq!((lake.number("rank"), lake.text("no such")), (7, ""));
        assert!(lake.kind == Kind::Area);
        assert_eq!(lake.lines, [[vec2(0.0, 0.0), vec2(0.5, 0.0), vec2(0.5, 0.5)]]);
    }

    #[test]
    fn a_broken_tile_is_no_tile() {
        let whole = a_lake();
        assert!(read(&whole[..whole.len() - 3]).is_none());
        assert!(read(&[0xff; 12]).is_none());
        assert_eq!(read(&[]).map(|l| l.len()), Some(0));
        // It says that it closes a ring more often than anybody could wait for.
        assert_eq!(lines(&[u64::MAX], 1.0), Some(Vec::new()));
    }
}
