//! The window around the apps: wallpaper, top bar, dock and the change between pages.

use std::sync::mpsc::{Receiver, channel};

use alovira::paint::{Mask, Outline};
use alovira::prelude::*;
use alovira::{Context, Spring};

use crate::apps::{files, glass, messages, music, nursery, photos, settings, tasks, weather};
use crate::art;

/// The apps, in the order of the dock.
pub const PAGES: [(Icon, &str); 9] = [
    (Icon::Music, "Music"),
    (Icon::Chat, "Messages"),
    (Icon::Cloud, "Weather"),
    (Icon::Photo, "Photos"),
    (Icon::Check, "Tasks"),
    (Icon::Folder, "Files"),
    (Icon::Leaf, "Nursery"),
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
    /// The wallpaper that is computed at the moment.
    painting: Option<(usize, Receiver<Vec<u8>>)>,
    /// The wallpaper that is on the screen. It stays until the next one is ready.
    behind: usize,
    dropped: Option<Wallpaper>,
    covers: Vec<ImageId>,
    mark: Option<ImageId>,
    shown: Option<usize>,
    appear: Spring,
    music: music::Music,
    messages: messages::Messages,
    weather: weather::Weather,
    /// The photo editor.
    pub photos: photos::Photos,
    tasks: tasks::Tasks,
    /// The file browser.
    pub files: files::Files,
    /// The shop for plants.
    pub nursery: nursery::Nursery,
    settings: settings::Settings,
    /// Whether the commands are shown.
    pub commands: bool,
    /// Whether the note is shown, and its place and text.
    pub noting: bool,
    note_place: Rect,
    note: String,
    glass: glass::Studio,
}

impl Program for Showcase {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.theme.accent = Color::hex(0x0F9A6C);
        self.covers = (0..art::COVERS).map(|_| ctx.new_image()).collect();
        self.mark = Some(ctx.new_image());
        self.images_lost(ctx);
    }

    /// Computes the pictures, at the start and when the graphics card has lost them.
    fn images_lost(&mut self, ctx: &mut Context) {
        for (i, cover) in self.covers.iter().enumerate() {
            ctx.update_image(*cover, art::COVER, art::COVER, art::cover(i));
        }
        // Wallpapers are computed again when they are shown. A dropped picture is gone.
        let wallpapers = self.wallpapers.iter_mut().filter_map(Option::take);
        for old in wallpapers.chain(self.dropped.take()) {
            ctx.remove_image(old.image);
        }
        let mark = include_bytes!("../../../assets/icon/alovira-256.png");
        if let (Some(id), Ok(mark)) = (self.mark, image::load_from_memory(mark)) {
            let pixels = mark.into_rgba8();
            ctx.update_image(id, pixels.width(), pixels.height(), pixels.into_raw());
        }
    }

    fn ui(&mut self, ui: &mut Ui) {
        self.take_dropped_files(ui);
        let wallpaper = self.current_wallpaper(ui.ctx);
        let dark = art::WALLPAPERS.get(self.behind).is_some_and(|w| w.1);
        ui.ctx.theme.dark = match self.appearance {
            0 => dark,
            n => n == 2,
        };
        ui.surface = ui.ctx.theme.content();
        if let Some(w) = wallpaper {
            ui.wallpaper(w.image, w.size);
        }

        let screen = ui.ctx.screen();
        let page =
            Rect::from_min_max(vec2(MARGIN, TOP_BAR), vec2(screen.max.x - MARGIN, screen.max.y));
        self.page(ui, page);
        self.top_bar(ui, screen);
        let center = vec2(screen.center().x, screen.max.y - 46.0);
        TabBar::new(&mut self.page, &PAGES).center(center).show(ui);
        self.tasks.tick(ui);
        self.note(ui);
        self.find_command(ui);
    }
}

impl Showcase {
    /// Hides the small windows over the photos.
    pub fn close_tools(&mut self) {
        self.photos.close_tools();
    }

    fn current_wallpaper(&mut self, ctx: &mut Context) -> Option<Wallpaper> {
        self.collect_painting(ctx);
        let wanted = self.wallpaper;
        if self.wallpapers.get(wanted).is_some_and(Option::is_none) {
            // Computed when it is needed, so that the window opens at once.
            let before = self.wallpapers.get(self.behind).copied().unwrap_or(self.dropped);
            match ctx.waker.clone().filter(|_| before.is_some()) {
                // It takes many frames, so the last one is shown in the meantime.
                Some(waker) => {
                    if self.painting.is_none() {
                        let (sender, pixels) = channel();
                        std::thread::spawn(move || {
                            // It can only fail when the program is ending anyway.
                            _ = sender.send(art::wallpaper(wanted));
                            waker.wake();
                        });
                        self.painting = Some((wanted, pixels));
                    }
                    return before;
                }
                None => self.hang(ctx, wanted, art::wallpaper(wanted)),
            }
        }
        self.behind = wanted;
        self.wallpapers.get(wanted).copied().unwrap_or(self.dropped)
    }

    /// Takes the wallpaper that another thread has computed.
    fn collect_painting(&mut self, ctx: &mut Context) {
        let Some((index, pixels)) = &self.painting else { return };
        if let Ok(pixels) = pixels.try_recv() {
            let index = *index;
            self.painting = None;
            self.hang(ctx, index, pixels);
        }
    }

    fn hang(&mut self, ctx: &mut Context, index: usize, pixels: Vec<u8>) {
        let (w, h) = art::SIZE;
        let size = vec2(w as f32, h as f32);
        self.wallpapers[index] = ctx.add_image(w, h, pixels).map(|image| Wallpaper { image, size });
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
                6 => sheet(ui, |ui| self.nursery.ui(ui)),
                7 => self.settings.ui(ui),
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
        let place = rect(screen.max.x - MARGIN - 80.0, 14.0, 36.0, 36.0);
        ui.at(Id::new("find"), place, |ui| {
            let find = Button::icon_only(Icon::Search);
            self.commands |= ui.add(find).tooltip(ui, "Commands (Ctrl K)").clicked();
        });
        let place = rect(screen.max.x - MARGIN - 36.0, 14.0, 36.0, 36.0);
        ui.at(Id::new("look"), place, |ui| {
            let button = MenuButton::icon_only(Icon::Sliders).name("Look").menu_width(236.0);
            button.show(ui, |ui| self.look(ui));
        });
    }

    /// A note that stays above every page.
    fn note(&mut self, ui: &mut Ui) {
        let window = Window::new("Note").open(&mut self.noting).place(&mut self.note_place);
        let window = window.position((60.0, 120.0)).width(290.0).height(230.0);
        window.resizable((210.0, 150.0)).snaps().show(ui, |ui| {
            let size = ui.area().size();
            // Whole lines that fit, with what the field has around them.
            let rows = ((size.y - 22.0) / 18.0).floor().max(1.0) as usize;
            ui.add(TextField::new("Write something", &mut self.note).rows(rows).width(size.x));
        });
    }

    /// Everything that can be done from the keyboard.
    fn find_command(&mut self, ui: &mut Ui) {
        if ui.ctx.input.take_shortcut('k') {
            self.commands ^= true;
        }
        const LOOKS: [(Icon, &str); 3] = [
            (Icon::Photo, "Appearance: follow the wallpaper"),
            (Icon::Sun, "Appearance: light"),
            (Icon::Moon, "Appearance: dark"),
        ];
        let pages = PAGES.iter().map(|p| PaletteItem::new(format!("Go to {}", p.1)).icon(p.0));
        let looks = LOOKS.iter().map(|l| PaletteItem::new(l.1).icon(l.0).keywords("theme"));
        let made_of = Finish::ALL.iter().map(|f| {
            PaletteItem::new(format!("Made of {}", f.0.to_lowercase()))
                .icon(Icon::Palette)
                .keywords("surface material")
        });
        let papers = art::WALLPAPERS
            .iter()
            .map(|w| PaletteItem::new(format!("Wallpaper: {}", w.0)).icon(Icon::Photo));
        let note = PaletteItem::new("Show or hide the note").icon(Icon::Pencil);
        let icons = PaletteItem::new("Find an icon").icon(Icon::Search).keywords("symbol");
        let items: Vec<_> =
            pages.chain([note, icons]).chain(looks).chain(made_of).chain(papers).collect();
        let palette = CommandPalette::new("What do you want to do?");
        let Some(mut i) = palette.show(ui, &mut self.commands, &items) else { return };
        // The items come in groups, one after the other.
        if i < PAGES.len() {
            self.page = i;
            return;
        }
        i -= PAGES.len();
        if i == 0 {
            self.noting ^= true;
            return;
        }
        if i == 1 {
            self.page = PAGES.iter().position(|p| p.1 == "Files").unwrap_or(0);
            self.files.view = 2;
            return;
        }
        i -= 2;
        if i < LOOKS.len() {
            self.appearance = i;
            return;
        }
        i -= LOOKS.len();
        match Finish::ALL.get(i) {
            Some(f) => ui.ctx.theme = ui.ctx.theme.clone().made_of(f.1),
            None => self.wallpaper = i - Finish::ALL.len(),
        }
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
