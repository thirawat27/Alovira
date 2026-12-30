//! The window around the apps: wallpaper, top bar, dock and the change between pages.

use std::sync::LazyLock;
use std::sync::mpsc::{Receiver, channel};

use alovira::paint::{Mask, Outline};
use alovira::prelude::*;
use alovira::{Context, Spring};

use crate::apps::{
    bakery, cinema, club, files, glass, messages, music, nursery, photos, pieces, settings, tasks,
    waterworks, weather,
};
use crate::art;

/// The apps, in the order of the dock.
pub const PAGES: [(Icon, &str); 14] = [
    (Icon::Music, "Music"),
    (Icon::Chat, "Messages"),
    (Icon::Cloud, "Weather"),
    (Icon::Photo, "Photos"),
    (Icon::Check, "Tasks"),
    (Icon::Folder, "Files"),
    (Icon::Leaf, "Nursery"),
    (Icon::Team, "Club"),
    (alovira::icons::BREAD, "Bakery"),
    (alovira::icons::FAUCET, "Waterworks"),
    (alovira::icons::TICKET, "Cinema"),
    (alovira::icons::SHAPES, "Pieces"),
    (Icon::Gear, "Settings"),
    (Icon::Drop, "Glass"),
];

/// Color of what counts, unless a style brings its own.
const ACCENT: Color = Color::hex(0x0F9A6C);

/// Changes the whole look.
pub fn wear(ctx: &mut Context, style: &Style) {
    ctx.theme.accent = ACCENT;
    ctx.theme = ctx.theme.clone().styled(style);
}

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

/// What an entry of the commands does. The numbers are places in their lists.
enum Does {
    Open(usize),
    Note,
    FindIcon,
    Appear(usize),
    MakeOf(Finish),
    Wear(usize),
    Hang(usize),
}

/// Everything that can be done from the keyboard, and what each entry does. It is always the same, so
/// it is only put together once.
static COMMANDS: LazyLock<(Vec<Does>, Vec<PaletteItem>)> = LazyLock::new(|| {
    const LOOKS: [(Icon, &str); 3] = [
        (Icon::Photo, "Appearance: follow the wallpaper"),
        (Icon::Sun, "Appearance: light"),
        (Icon::Moon, "Appearance: dark"),
    ];
    let mut commands = Vec::new();
    for (i, (icon, name)) in PAGES.into_iter().enumerate() {
        commands.push((Does::Open(i), PaletteItem::new(format!("Go to {name}")).icon(icon)));
    }
    let note = PaletteItem::new("Show or hide the note").icon(Icon::Pencil);
    commands.push((Does::Note, note));
    let icons = PaletteItem::new("Find an icon").icon(Icon::Search).keywords("symbol");
    commands.push((Does::FindIcon, icons));
    for (i, (icon, name)) in LOOKS.into_iter().enumerate() {
        let look = PaletteItem::new(name).icon(icon).keywords("theme");
        commands.push((Does::Appear(i), look));
    }
    for (name, finish) in Finish::ALL {
        let made = PaletteItem::new(format!("Made of {}", name.to_lowercase()));
        let made = made.icon(Icon::Palette).keywords("surface material");
        commands.push((Does::MakeOf(finish), made));
    }
    for (i, style) in Style::ALL.iter().enumerate() {
        let worn = PaletteItem::new(format!("Style: {}", style.name)).icon(Icon::Palette);
        commands.push((Does::Wear(i), worn.keywords("look design theme")));
    }
    for (i, wallpaper) in art::WALLPAPERS.iter().enumerate() {
        let paper = PaletteItem::new(format!("Wallpaper: {}", wallpaper.0)).icon(Icon::Photo);
        commands.push((Does::Hang(i), paper));
    }
    commands.into_iter().unzip()
});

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
    /// The club of people who paddle.
    pub club: club::Club,
    /// The bakery.
    pub bakery: bakery::Bakery,
    /// The water of a city.
    pub waterworks: waterworks::Waterworks,
    /// The cinema.
    pub cinema: cinema::Cinema,
    /// Pieces that are good to know.
    pub pieces: pieces::Pieces,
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
        ctx.theme.accent = ACCENT;
        self.covers = (0..art::COVERS).map(|_| ctx.new_image()).collect();
        self.mark = Some(ctx.new_image());
        self.images_lost(ctx);
    }

    /// Computes the pictures, at the start and when the graphics card has lost them.
    fn images_lost(&mut self, ctx: &mut Context) {
        self.waterworks.images_lost(ctx);
        for (i, cover) in self.covers.iter().enumerate() {
            ctx.update_image(*cover, art::COVER, art::COVER, art::cover(i));
        }
        // Wallpapers are computed again when they are shown. A dropped picture is gone.
        let wallpapers = self.wallpapers.iter_mut().filter_map(Option::take);
        for old in wallpapers.chain(self.dropped.take()) {
            ctx.remove_image(old.image);
        }
        if self.wallpaper >= art::WALLPAPERS.len() {
            self.wallpaper = 0;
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
        // Without glass there is nothing to see it through.
        if let Some(w) = wallpaper.filter(|_| !ui.ctx.theme.is_flat()) {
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
        // It is there already when all pictures were lost while a thread computed this one.
        if let Some(old) = self.wallpapers[index].take() {
            ctx.remove_image(old.image);
        }
        self.wallpapers[index] = ctx.add_image(w, h, pixels).map(|image| Wallpaper { image, size });
    }

    /// Whether the open page takes dropped files itself.
    fn keeps_files(&self) -> bool {
        PAGES[self.page].1 == "Club" && self.club.view == club::HELP
    }

    /// Hangs a dropped picture behind the pages.
    fn take_dropped_files(&mut self, ui: &mut Ui) {
        if self.keeps_files() {
            return;
        }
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
                7 => sheet(ui, |ui| self.club.ui(ui)),
                8 => sheet(ui, |ui| self.bakery.ui(ui, covers)),
                9 => sheet(ui, |ui| self.waterworks.ui(ui)),
                10 => sheet(ui, |ui| self.cinema.ui(ui, covers)),
                11 => sheet(ui, |ui| self.pieces.ui(ui)),
                12 => self.settings.ui(ui),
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
        let round = ui.ctx.theme.pill(vec2(126.0, 40.0));
        let bar = |name, r| {
            let panel = Panel::new(name, r).corners(round).material(material);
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

    /// Finds and does one of the [`COMMANDS`].
    fn find_command(&mut self, ui: &mut Ui) {
        if ui.ctx.input.take_shortcut('k') {
            self.commands ^= true;
        }
        let palette = CommandPalette::new("What do you want to do?", &mut self.commands);
        let Some(chosen) = palette.show(ui, &COMMANDS.1) else { return };
        match COMMANDS.0[chosen] {
            Does::Open(page) => self.page = page,
            Does::Note => self.noting ^= true,
            Does::FindIcon => {
                self.page = PAGES.iter().position(|p| p.1 == "Files").unwrap_or(0);
                self.files.view = files::ICONS;
            }
            Does::Appear(look) => self.appearance = look,
            Does::MakeOf(finish) => ui.ctx.theme = ui.ctx.theme.clone().made_of(finish),
            Does::Wear(style) => wear(ui.ctx, &Style::ALL[style]),
            Does::Hang(wallpaper) => self.wallpaper = wallpaper,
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
    let theme = &ui.ctx.theme;
    let color = if theme.dark { Color::hex(0x161A19) } else { Color::hex(0xF8F9F5) };
    // A style has its own background, and the page lies right on it.
    let (color, corners) = match theme.background {
        Some(_) => (Color::TRANSPARENT, Corners::Sharp),
        None => (color, theme.corners(26.0, area.size())),
    };
    ui.painter().fill(area, corners, color);
    let outline = Outline::new(area, corners);
    let mask = Mask::inside(outline);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn something_hangs_behind_the_pages_after_a_dropped_picture_is_lost() {
        let (mut ctx, mut app) = (Context::default(), Showcase::default());
        app.setup(&mut ctx);
        let image = ctx.add_image(1, 1, vec![255; 4]).expect("one pixel");
        app.dropped = Some(Wallpaper { image, size: vec2(1.0, 1.0) });
        app.wallpaper = art::WALLPAPERS.len();
        assert_eq!(app.current_wallpaper(&mut ctx).map(|w| w.image), Some(image));
        app.images_lost(&mut ctx);
        assert!(app.current_wallpaper(&mut ctx).is_some_and(|w| w.image != image));
    }

    #[test]
    fn only_the_club_keeps_dropped_photos() {
        let mut app = Showcase::default();
        assert!(!app.keeps_files());
        app.page = PAGES.iter().position(|p| p.1 == "Club").expect("the club");
        assert!(!app.keeps_files(), "its first view has no place for them");
        app.club.view = club::HELP;
        assert!(app.keeps_files());
    }
}
