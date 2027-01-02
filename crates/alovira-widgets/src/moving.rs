//! Pictures that move.

mod gif;
#[cfg(feature = "webp")]
mod webp;

use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Context, Corners, ImageId, Response, Sense, Ui, Widget, vec2};

use self::gif::Gif;
#[cfg(feature = "webp")]
use self::webp::Webp;
use crate::util::Text;

#[derive(Clone, Debug)]
enum Source {
    Gif(Box<Gif>),
    #[cfg(feature = "webp")]
    Webp(Box<Webp>),
    /// Pixels of whole pictures, and how long each is seen.
    Pictures(Vec<(Vec<u8>, Duration)>),
}

/// A picture that moves, for a [`Film`]. Keep it with the other things of the program.
///
/// It reads GIF files by itself, and WebP files with the feature `webp`. Pictures of other formats come from a crate
/// that reads them, by [`Animation::from_pictures`].
#[derive(Debug)]
pub struct Animation {
    source: Source,
    width: u32,
    height: u32,
    /// How often it plays. Zero is for ever.
    plays: u32,
    image: Option<ImageId>,
    /// The picture that is seen, and since when.
    at: usize,
    since: Option<f64>,
    played: u32,
    /// The picture that the graphics card has.
    given: Option<usize>,
}

impl Animation {
    /// The film in a GIF file. `None` if there is no picture in it.
    pub fn gif(file: impl Into<Vec<u8>>) -> Option<Self> {
        let gif = Gif::new(file.into())?;
        let (width, height, plays) = (gif.width as u32, gif.height as u32, gif.plays);
        Some(Self::new(Source::Gif(Box::new(gif)), (width, height), plays))
    }

    /// The film in a WebP file, or its picture when there is only one. `None` if there is none in it.
    ///
    /// ```
    /// use alovira_widgets::Animation;
    ///
    /// assert!(Animation::webp(*b"no picture").is_none());
    /// ```
    #[cfg(feature = "webp")]
    pub fn webp(file: impl Into<Vec<u8>>) -> Option<Self> {
        let webp = Webp::new(file.into())?;
        let (width, height, plays) = (webp.width as u32, webp.height as u32, webp.plays);
        Some(Self::new(Source::Webp(Box::new(webp)), (width, height), plays))
    }

    /// A film of pictures that all have the same size, with how long each is seen. They are 8 bit RGBA, row by
    /// row, not premultiplied. `None` if there are none, or if one does not fit the size.
    pub fn from_pictures(
        width: u32,
        height: u32,
        pictures: Vec<(Vec<u8>, Duration)>,
    ) -> Option<Self> {
        let bytes = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
        if bytes == 0 || pictures.is_empty() || pictures.iter().any(|p| p.0.len() != bytes) {
            return None;
        }
        Some(Self::new(Source::Pictures(pictures), (width, height), 0))
    }

    fn new(source: Source, (width, height): (u32, u32), plays: u32) -> Self {
        let (image, since, given) = (None, None, None);
        Self { source, width, height, plays, image, at: 0, since, played: 0, given }
    }

    /// How often it plays, instead of what the file says. `None` is for ever.
    pub fn plays(mut self, times: Option<u32>) -> Self {
        self.plays = times.map_or(0, |t| t.max(1));
        self
    }

    /// Width and height in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// How many pictures it has.
    pub fn count(&self) -> usize {
        match &self.source {
            Source::Gif(gif) => gif.count(),
            #[cfg(feature = "webp")]
            Source::Webp(webp) => webp.count(),
            Source::Pictures(all) => all.len(),
        }
    }

    /// The picture that is seen, counted from zero.
    pub fn at(&self) -> usize {
        self.at
    }

    /// The pixels of the picture that is seen: 8 bit RGBA, row by row, not premultiplied. This is what
    /// [`Context::add_image`] takes, for a picture that is shown without a [`Film`].
    pub fn pixels(&mut self) -> &[u8] {
        match &mut self.source {
            Source::Gif(gif) => gif.picture(self.at),
            #[cfg(feature = "webp")]
            Source::Webp(webp) => webp.picture(self.at),
            Source::Pictures(all) => &all[self.at].0,
        }
    }

    /// Goes to a picture. The first one starts the film anew.
    pub fn go_to(&mut self, picture: usize) {
        self.at = picture.min(self.count() - 1);
        self.since = None;
        if picture == 0 {
            self.played = 0;
        }
    }

    /// Whether it played as often as it should.
    pub fn is_over(&self) -> bool {
        self.plays > 0 && self.played >= self.plays
    }

    /// Frees it on the graphics card. It is there again when it is shown.
    pub fn free(&mut self, ctx: &mut Context) {
        if let Some(image) = self.image.take() {
            ctx.remove_image(image);
        }
        self.given = None;
    }

    fn wait(&self, i: usize) -> f64 {
        /// None is seen for less, or two could be due at once.
        const LEAST: f64 = 0.01;
        let wait = match &self.source {
            Source::Gif(gif) => gif.wait(i),
            #[cfg(feature = "webp")]
            Source::Webp(webp) => webp.wait(i),
            Source::Pictures(all) => all[i].1,
        };
        wait.as_secs_f64().max(LEAST)
    }

    /// Goes to the picture that is due. Returns how long it is still seen, if another one follows.
    fn advance(&mut self, time: f64) -> Option<f64> {
        /// After a longer break, such as one behind another tab, it goes on where it was.
        const BREAK: f64 = 0.5;
        if self.count() < 2 || self.is_over() {
            return None;
        }
        let mut since = self.since.unwrap_or(time);
        if time - since > self.wait(self.at) + BREAK {
            since = time - self.wait(self.at);
        }
        while time - since >= self.wait(self.at) - 1e-6 {
            since += self.wait(self.at);
            if self.at + 1 < self.count() {
                self.at += 1;
                continue;
            }
            self.played += 1;
            if self.is_over() {
                // The last picture stays.
                self.since = None;
                return None;
            }
            self.at = 0;
        }
        self.since = Some(since);
        Some(since + self.wait(self.at) - time)
    }

    fn give(&mut self, ctx: &mut Context) -> ImageId {
        let image = *self.image.get_or_insert_with(|| ctx.new_image());
        if self.given != Some(self.at) {
            let pixels = self.pixels().to_vec();
            ctx.update_image(image, self.width, self.height, pixels);
            self.given = Some(self.at);
        }
        image
    }
}

/// Shows an [`Animation`]. It only plays while it can be seen, and stands still for those who want less motion.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Animation, Film};
///
/// fn sticker(ui: &mut Ui, cat: &mut Animation) {
///     ui.add(Film::new("A cat that waves", cat).width(160.0));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Film<'a> {
    name: Text<'a>,
    film: &'a mut Animation,
    width: Option<f32>,
    corners: Corners,
    paused: bool,
}

impl<'a> Film<'a> {
    /// The name tells those who cannot see it what is in it.
    pub fn new(name: impl Into<Text<'a>>, film: &'a mut Animation) -> Self {
        Self { name: name.into(), film, width: None, corners: Corners::Sharp, paused: false }
    }

    /// Width in points. Otherwise a pixel is a point, as far as there is room. The height follows.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(1.0));
        self
    }

    /// Shape of the corners.
    pub fn corners(mut self, corners: impl Into<Corners>) -> Self {
        self.corners = corners.into();
        self
    }

    /// Stands still at its picture.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }
}

impl Widget for Film<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("film", &*self.name));
        let (w, h) = (self.film.width as f32, self.film.height as f32);
        let width = self.width.unwrap_or(w).min(ui.available_width().max(1.0));
        let r = ui.allocate_response(id, vec2(width, width * h / w), Sense::Click);
        let seen = r.rect.intersects(ui.clip()) && !ui.ctx.is_hidden();
        if seen {
            let time = ui.ctx.time();
            if self.paused || ui.ctx.theme.reduce_motion {
                self.film.since = None;
            } else if let Some(rest) = self.film.advance(time) {
                let rest = Duration::try_from_secs_f64(rest.max(0.001));
                ui.ctx.request_repaint_after(rest.unwrap_or(Duration::MAX));
            }
            let image = self.film.give(ui.ctx);
            let corners = ui.ctx.theme.corners(self.corners, r.rect.size());
            ui.painter().image(r.rect, corners, image);
        } else {
            self.film.since = None;
        }
        ui.describe(|| AccessNode::new(id, Role::Image, r.rect, &*self.name));
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three(plays: Option<u32>) -> Animation {
        let wait = |ms| (vec![9; 4], Duration::from_millis(ms));
        Animation::from_pictures(1, 1, vec![wait(100), wait(50), wait(100)]).unwrap().plays(plays)
    }

    #[test]
    fn pictures_follow_their_times() {
        let mut a = three(Some(2));
        let mut seen = Vec::new();
        for i in 0..12 {
            a.advance(f64::from(i) * 0.05);
            seen.push(a.at());
        }
        assert_eq!(seen, [0, 0, 1, 2, 2, 0, 0, 1, 2, 2, 2, 2]);
        assert!(a.is_over() && a.advance(9.0).is_none());
        a.go_to(0);
        assert!(!a.is_over() && a.advance(9.0).is_some_and(|r| (r - 0.1).abs() < 1e-6));
    }

    #[test]
    fn a_long_break_is_not_caught_up() {
        let mut a = three(None);
        a.advance(0.0);
        a.advance(1000.0);
        assert_eq!(a.at(), 1);
        // A slow program leaves pictures out.
        a.advance(1000.2);
        assert_eq!(a.at(), 0);
    }

    #[test]
    fn a_picture_may_stay_for_ever() {
        let pictures = [Duration::MAX, Duration::ZERO].map(|wait| (vec![9; 4], wait)).to_vec();
        let mut a = Animation::from_pictures(1, 1, pictures).unwrap();
        let mut ctx = Context::new(alovira_core::text::TextEngine::from_fonts([]));
        let view = alovira_core::context::Viewport::new(alovira_core::vec2(100.0, 100.0), 1.0);
        for i in 0..3 {
            ctx.run(view, f64::from(i), [], |ctx| {
                crate::run(ctx, |ui| _ = ui.add(Film::new("A", &mut a)));
            });
        }
        assert_eq!(a.at(), 0);
    }

    #[test]
    fn sizes_have_to_fit() {
        let one = |n| vec![(vec![0; n], Duration::ZERO)];
        assert!(Animation::from_pictures(2, 2, one(15)).is_none());
        assert!(Animation::from_pictures(0, 2, one(0)).is_none());
        assert!(Animation::from_pictures(2, 2, vec![]).is_none());
        assert!(Animation::from_pictures(u32::MAX, u32::MAX, one(4)).is_none());
        assert_eq!(Animation::from_pictures(2, 2, one(16)).unwrap().count(), 1);
        assert!(Animation::gif(*b"GIF89a").is_none());
    }
}
