//! The window around the apps: wallpaper, top bar, dock and the change between pages.

use alovira::paint::{Mask, Outline};
use alovira::prelude::*;
use alovira::{Context, Spring};

use crate::apps::{files, glass, messages, music, photos, settings, tasks, weather};
use crate::art;

/// The apps, in the order of the dock.
pub const PAGES: [(Icon, &str); 8] = [
    (Icon::Music, "Music"),
    (Icon::Chat, "Messages"),
    (Icon::Cloud, "Weather"),
    (Icon::Photo, "Photos"),
    (Icon::Check, "Tasks"),
    (Icon::Folder, "Files"),
    (Icon::Gear, "Settings"),
    (Icon::Drop, "Glass"),
];

/// Height at the bottom of a page that the dock covers.
pub const DOCK: f32 = 92.0;

const MARGIN: f32 = 16.0;
const TOP_BAR: f32 = 64.0;

/// A picture on the graphics card and its size in pixels.
#[derive(Clone, Copy)]
pub struct Wallpaper {
    image: ImageId,
    size: Vec2,
}

/// The whole program.
#[derive(Default)]
pub struct Showcase {
    /// Index in [`PAGES`].
    pub page: usize,
    /// Index in [`art::WALLPAPERS`], or one more for a dropped picture.
    pub wallpaper: usize,
    /// 0 follows the wallpaper, 1 is light and 2 is dark.
    pub appearance: usize,
    wallpapers: [Option<Wallpaper>; art::WALLPAPERS.len()],
    dropped: Option<Wallpaper>,
    covers: Vec<ImageId>,
    mark: Option<ImageId>,
    shown: Option<usize>,
    appear: Spring,
    music: music::Music,
    messages: messages::Messages,
    weather: weather::Weather,
    photos: photos::Photos,
    tasks: tasks::Tasks,
    files: files::Files,
    settings: settings::Settings,
    glass: glass::Studio,
}

impl Program for Showcase {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.theme.accent = Color::hex(0x0F9A6C);
        let upload = |i| ctx.add_image(art::COVER, art::COVER, art::cover(i));
        self.covers = (0..art::COVERS).filter_map(upload).collect();
        let mark = include_bytes!("../../../assets/icon/alovira-256.png");
        if let Ok(mark) = image::load_from_memory(mark) {
            let pixels = mark.into_rgba8();
            self.mark = ctx.add_image(pixels.width(), pixels.height(), pixels.into_raw());
        }
    }

    fn ui(&mut self, ui: &mut Ui) {
        self.take_dropped_files(ui);
        let dark = art::WALLPAPERS.get(self.wallpaper).is_some_and(|w| w.1);
        ui.ctx.theme.dark = match self.appearance {
            0 => dark,
            n => n == 2,
        };
        ui.surface = ui.ctx.theme.content();
        if let Some(w) = self.current_wallpaper(ui.ctx) {
            ui.wallpaper(w.image, w.size);
        }

        let screen = ui.ctx.screen();
        let page =
            Rect::from_min_max(vec2(MARGIN, TOP_BAR), vec2(screen.max.x - MARGIN, screen.max.y));
        self.page(ui, page);
        self.top_bar(ui, screen);
        let center = vec2(screen.center().x, screen.max.y - 46.0);
        TabBar::new(&mut self.page, &PAGES).center(center).show(ui);
    }
}

impl Showcase {
    fn current_wallpaper(&mut self, ctx: &mut Context) -> Option<Wallpaper> {
        let Some(slot) = self.wallpapers.get_mut(self.wallpaper) else { return self.dropped };
        // Computed when it is needed, so that the window opens at once.
        if slot.is_none() {
            let (w, h) = art::SIZE;
            *slot = ctx
                .add_image(w, h, art::wallpaper(self.wallpaper))
                .map(|image| Wallpaper { image, size: vec2(w as f32, h as f32) });
        }
        *slot
    }

    fn take_dropped_files(&mut self, ui: &mut Ui) {
        for path in std::mem::take(&mut ui.ctx.input.files) {
            match image::open(&path) {
                Ok(picture) => {
                    let most = picture.width().max(picture.height());
                    let picture = if most > 2400 { picture.thumbnail(2400, 2400) } else { picture };
                    let pixels = picture.into_rgba8();
                    let (w, h) = pixels.dimensions();
                    if let Some(image) = ui.ctx.add_image(w, h, pixels.into_raw()) {
                        if let Some(old) = self.dropped.take() {
                            ui.ctx.remove_image(old.image);
                        }
                        self.dropped = Some(Wallpaper { image, size: vec2(w as f32, h as f32) });
                        self.wallpaper = art::WALLPAPERS.len();
                    }
                }
                Err(e) => ui.toast_with(Icon::Warning, format!("This is not a picture: {e}")),
            }
        }
    }

    fn page(&mut self, ui: &mut Ui, area: Rect) {
        if self.shown.replace(self.page).is_some_and(|p| p != self.page) {
            self.appear = Spring::new(0.0);
        } else if ui.ctx.frame() <= 1 {
            self.appear = Spring::new(1.0);
        }
        let motion = ui.ctx.motion(Motion::new(0.42, 1.0));
        let dt = ui.ctx.dt();
        if self.appear.step(1.0, motion, dt) {
            ui.ctx.request_repaint();
        }
        let k = self.appear.value.clamp(0.0, 1.0);
        let place = area.translate(vec2(0.0, 12.0 * (1.0 - k)));
        let covers = &self.covers;
        ui.faded(k, |ui| {
            ui.at(Id::new(("page", self.page)), place, |ui| match self.page {
                0 => sheet(ui, |ui| self.music.ui(ui, covers)),
                1 => sheet(ui, |ui| self.messages.ui(ui)),
                2 => self.weather.ui(ui),
                3 => sheet(ui, |ui| self.photos.ui(ui, covers)),
                4 => sheet(ui, |ui| self.tasks.ui(ui)),
                5 => sheet(ui, |ui| self.files.ui(ui)),
                6 => self.settings.ui(ui),
                _ => self.glass.ui(ui, self.mark),
            })
        });
        if k < 1.0 {
            ui.painter().blur(area, 0.0, 8.0 * (1.0 - k), 1.0);
        }
    }

    /// The name on the left, and what the window looks like on the right.
    fn top_bar(&mut self, ui: &mut Ui, screen: Rect) {
        let material = ui.ctx.theme.regular;
        let bar = |name, r| {
            let panel = Panel::new(name, r).corners(Corners::Capsule).material(material);
            panel.padding((14.0, 6.0)).adaptive()
        };
        bar("name", rect(MARGIN, 12.0, 126.0, 40.0)).show(ui, |ui| {
            ui.row(|ui| {
                ui.spacing = 8.0;
                if let Some(mark) = self.mark {
                    ui.image(mark, (28.0, 28.0), 0.0);
                }
                ui.strong("Alovira");
            });
        });
        let place = rect(screen.max.x - MARGIN - 36.0, 14.0, 36.0, 36.0);
        ui.at(Id::new("look"), place, |ui| {
            let button = MenuButton::icon_only(Icon::Sliders).name("Look").menu_width(236.0);
            button.show(ui, |ui| self.look(ui));
        });
    }

    fn look(&mut self, ui: &mut Ui) {
        ui.padded((10.0, 6.0), |ui| {
            ui.spacing = 8.0;
            let width = ui.available_width();
            let looks = ["Auto", "Light", "Dark"];
            ui.add(Segmented::new(&mut self.appearance, &looks).width(width));
            ui.caption("Tint of the glass");
            let mut tint = ui.ctx.theme.glass_tint;
            ui.add(Slider::new("Glass tint", &mut tint, 0.0..=1.0).width(width));
            ui.ctx.theme.glass_tint = tint;
        });
        ui.separator();
        let names = art::WALLPAPERS.iter().map(|w| w.0);
        let dropped = self.dropped.is_some().then_some("Dropped picture");
        for (i, name) in names.chain(dropped).enumerate() {
            let item = MenuItem::new(name).checked(i == self.wallpaper).keep_open();
            if ui.add(item).clicked() {
                self.wallpaper = i;
            }
        }
    }
}

/// An opaque window background, for apps that do not show the wallpaper.
fn sheet(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let area = ui.area().inset(Insets { bottom: MARGIN, ..Insets::default() });
    let color = if ui.ctx.theme.dark { Color::hex(0x161A19) } else { Color::hex(0xF8F9F5) };
    ui.painter().fill(area, 26.0, color);
    let outline = Outline::new(area, 26.0);
    let mask = Mask { outline, feather: Insets::default(), outside: false };
    let id = Id::new("sheet");
    ui.clipped(area, |ui| ui.masked(mask, |ui| ui.at(id, area, content)));
}

/// A page of cards that scrolls over the wallpaper.
pub fn over_wallpaper(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let area = Scroll::vertical().fade(20.0, 60.0).insets(8.0, DOCK + 8.0);
    area.show(ui, |ui| {
        ui.centered(980.0, |ui| {
            ui.spacing = 14.0;
            content(ui);
        });
    });
}
