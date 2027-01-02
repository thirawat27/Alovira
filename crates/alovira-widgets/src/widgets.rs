//! The short way to every widget.

use std::hash::Hash;
use std::ops::RangeInclusive;

use alovira_core::access::Role;
use alovira_core::{
    Color, Context, Corners, Icon, Id, ImageId, Material, Placed, Rect, Response, TextStyle, Ui,
    Vec2, Weight,
};

use crate::util::{sealed, semibold};
use crate::{
    Badge, Button, Chip, ColorPicker, Gauge, MenuButton, MenuItem, Number, Progress, Scroll,
    Segmented, Setting, Slider, Spinner, Stepper, TabBar, Text, TextField, Toggle, button, card,
    choice, dialog, drag, exchange, field, float, fold, hover, inspect, navigate, popup, rows,
    show, status, toast, tooltip,
};

/// Runs a program for one frame and draws the messages it wants to show.
pub fn run<R>(ctx: &mut Context, f: impl FnOnce(&mut Ui) -> R) -> R {
    Ui::root(ctx, |ui| {
        let result = f(ui);
        toast::show(ui);
        inspect::show(ui);
        result
    })
}

fn say(ui: &mut Ui, text: &str, style: TextStyle, color: Color, role: Role) -> Response {
    let r = ui.text_as(text, &style, color, role);
    let mut response = Response::idle(Id::new(text), r);
    response.pointer = ui.ctx.input.pointer;
    let seen = r.intersect(ui.clip());
    // It takes no clicks from what lies below it, so it has to look for itself what lies above.
    response.hovered = response.pointer.is_some_and(|p| seen.contains(p)) && !ui.ctx.is_covered();
    response
}

/// Tells how important the headings are that were described since then.
pub(crate) fn set_level(ui: &mut Ui, since: usize, level: usize) {
    let headings = ui.ctx.described_since(since).iter_mut().filter(|n| n.role == Role::Heading);
    headings.for_each(|n| n.level = n.level.or(Some(level)));
}

/// Every widget as a method of [`Ui`].
///
/// Widgets find their state by their label. Two widgets of one region may share a label, and
/// [`Ui::keyed`] tells the items of a list apart.
///
/// Only [`Ui`] has it, and it gets more methods with new versions.
pub trait Widgets: sealed::Sealed {
    // ---- Text ----

    /// Text.
    fn label<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Less important text.
    fn secondary<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Small text.
    fn caption<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Bold text.
    fn strong<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Title of a page.
    fn heading<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Title of a part of a page.
    fn subheading<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Text that reacts to clicks, for something that happens in the program. See
    /// [`Widgets::hyperlink`] for one that opens a web address.
    fn text_button<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// The old name of [`Widgets::text_button`].
    #[deprecated(since = "0.10.0", note = "it has the name `text_button` now")]
    fn link<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Text in Markdown, whose links open in the browser. See [`Markdown`](crate::Markdown) for
    /// links of the program itself, and [`RichText`](crate::RichText) for a single piece of text.
    fn markdown<'t>(&mut self, text: impl Into<Text<'t>>);
    /// Text that opens a web address.
    fn hyperlink<'t>(&mut self, text: impl Into<Text<'t>>, url: &str) -> Response;
    /// Text that is copied with a click, such as the number of an order.
    fn copyable<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Keys that are pressed together, each drawn like one, such as `ui.keys(&["Ctrl", "K"])`.
    fn keys<S: AsRef<str>>(&mut self, keys: &[S]) -> Response;

    // ---- Buttons ----

    /// A button. See [`Button`] for more.
    fn button<'t>(&mut self, label: impl Into<Text<'t>>) -> Response;
    /// The most important button.
    fn prominent_button<'t>(&mut self, label: impl Into<Text<'t>>) -> Response;
    /// A round button with an icon.
    fn icon_button(&mut self, icon: Icon) -> Response;
    /// Icon buttons on one piece of glass, each with its name. Returns the clicked one.
    fn button_group(&mut self, items: &[(Icon, &str)]) -> Option<usize>;
    /// A round button that splits into colored drops. Returns the clicked one.
    fn split_button(&mut self, icon: Icon, items: &[(Icon, Color)]) -> Option<usize>;

    // ---- Values ----

    /// Chooses a number. See [`Slider`] for more.
    fn slider<'t, T: Number>(
        &mut self,
        name: impl Into<Text<'t>>,
        value: &mut T,
        range: RangeInclusive<T>,
    ) -> Response;
    /// Changes a number by one. See [`Stepper`] for more.
    fn stepper<'t, T: Number>(
        &mut self,
        name: impl Into<Text<'t>>,
        value: &mut T,
        range: RangeInclusive<T>,
    ) -> Response;
    /// A switch. See [`Toggle`] for more.
    fn toggle<'t>(&mut self, label: impl Into<Text<'t>>, on: &mut bool) -> Response;
    /// A check box.
    fn checkbox<'t>(&mut self, label: impl Into<Text<'t>>, on: &mut bool) -> Response;
    /// One choice of a group. A click stores `option` in `value`.
    fn radio<'t, T: PartialEq>(
        &mut self,
        label: impl Into<Text<'t>>,
        value: &mut T,
        option: T,
    ) -> Response;
    /// Picks one of a few options. See [`Segmented`] for more.
    fn segmented<S: AsRef<str>>(&mut self, selected: &mut usize, labels: &[S]) -> Response;
    /// Picks one of many options from a menu.
    fn combo<'t, S: AsRef<str>>(
        &mut self,
        name: impl Into<Text<'t>>,
        selected: &mut usize,
        options: &[S],
    ) -> Response;
    /// Like [`Widgets::combo`] with a width in points.
    fn combo_sized<'t, S: AsRef<str>>(
        &mut self,
        name: impl Into<Text<'t>>,
        selected: &mut usize,
        options: &[S],
        width: f32,
    ) -> Response;
    /// Picks a color. See [`ColorPicker`] for more.
    fn color_picker<'t>(&mut self, name: impl Into<Text<'t>>, color: &mut Color) -> Response;
    /// A line of text. See [`TextField`] for more.
    fn text_field<'t>(&mut self, hint: impl Into<Text<'t>>, text: &mut String) -> Response;
    /// A small label that is switched on and off. See [`Chip`] for more.
    fn chip<'t>(&mut self, label: impl Into<Text<'t>>, on: &mut bool) -> Response;
    /// A field to search with.
    fn search_field<'t>(&mut self, hint: impl Into<Text<'t>>, text: &mut String) -> Response;

    // ---- Menus ----

    /// A button that opens a menu.
    fn menu<'t, R>(
        &mut self,
        label: impl Into<Text<'t>>,
        items: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R>;
    /// A line of a menu. A click also closes the menu. See [`MenuItem`] for more.
    fn item<'t>(&mut self, label: impl Into<Text<'t>>) -> Response;

    /// Closes the popover, menu or bubble whose content this is part of.
    fn close_popover(&mut self);

    // ---- Navigation ----

    /// Rows for a side bar. The response tells whether another one was chosen.
    fn nav_list<S: AsRef<str>>(&mut self, selected: &mut usize, rows: &[(Icon, S)]) -> Response;
    /// A floating bar of tabs at the bottom of the region.
    fn tab_bar<S: AsRef<str>>(&mut self, selected: &mut usize, tabs: &[(Icon, S)]) -> Response;

    /// The way to a page, by the names of the ones above it. The last one is the page itself.
    /// Returns the index of the one that was clicked.
    fn breadcrumbs<S: AsRef<str>>(&mut self, names: &[S]) -> Option<usize>;
    /// Buttons for the pages of something long. `page` starts at 0.
    fn pagination(&mut self, page: &mut usize, count: usize) -> Response;
    /// How far one got through some steps. All are done when `current` is past the last one.
    fn steps<S: AsRef<str>>(&mut self, labels: &[S], current: usize) -> Response;

    // ---- Feedback ----

    /// A short word or number on a small plate. See [`Badge`] for more.
    fn badge<'t>(&mut self, text: impl Into<Text<'t>>) -> Response;
    /// Holds the place of something that is still loading.
    fn skeleton(&mut self, size: impl Into<Vec2>, corners: impl Into<Corners>) -> Response;
    /// A bar that fills from 0 to 1.
    fn progress(&mut self, value: f32) -> Response;
    /// A ring that fills from 0 to 1 around a label.
    fn gauge<'t>(&mut self, label: impl Into<Text<'t>>, value: f32) -> Response;
    /// Shows that something is going on. See [`Spinner`] for more.
    fn spinner(&mut self) -> Response;
    /// Shows a message at the top of the window for a moment.
    fn toast(&mut self, text: impl Into<String>);
    /// The same with an icon.
    fn toast_with(&mut self, icon: Icon, text: impl Into<String>);

    // ---- Groups ----

    /// Places widgets side by side, and goes on in the next line where there is no more room. The
    /// code runs once for each of them.
    fn flow(&mut self, count: usize, content: impl FnMut(&mut Ui, usize)) -> Rect;
    /// A line between things.
    fn separator(&mut self);
    /// A line between things with a few words in it, such as "or".
    fn divider<'t>(&mut self, text: impl Into<Text<'t>>);
    /// Names with their values, such as what is known about a file.
    fn facts<N: AsRef<str>, V: AsRef<str>>(&mut self, facts: &[(N, V)]);
    /// Groups content on a surface.
    fn card<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> Placed<R>;
    /// A card with a title.
    fn section<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R>;
    /// Groups content on glass.
    fn glass_card<R>(
        &mut self,
        material: Material,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R>;
    /// A title with controls at the end of the row. See [`Setting`] for more.
    fn setting<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        controls: impl FnOnce(&mut Ui) -> R,
    ) -> R;
    /// A title that shows or hides content. It starts closed.
    fn collapsing<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R>;
    /// The same, but it starts open.
    fn collapsing_open<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R>;
    /// Lets the user select the texts of the content with the mouse, and copy them, as in a browser: labels,
    /// headings, [`RichText`](crate::RichText), Markdown, code and plain tables. One selection goes over all of
    /// them. Two clicks select a word and three a paragraph. With a finger that rests, there is a menu to copy.
    /// What scrolls goes around it, because a selection in there would move with it.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::Widgets;
    ///
    /// fn page(ui: &mut Ui) {
    ///     ui.selectable(|ui| {
    ///         ui.heading("Order 1042");
    ///         ui.label("It leaves on Monday.");
    ///     });
    /// }
    /// ```
    fn selectable<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> R;
    /// Content that scrolls in the space that is left. See [`Scroll`] for more.
    fn scroll<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> R;
    /// A table with equally wide columns.
    fn table<H: AsRef<str>, C: AsRef<str>, W: AsRef<[C]>>(&mut self, header: &[H], rows: &[W]);
    /// An image of a size in points.
    fn image(
        &mut self,
        image: ImageId,
        size: impl Into<Vec2>,
        corners: impl Into<Corners>,
    ) -> Response;
    /// Fills the region with an image and keeps its proportions. `size` is the one of the
    /// image. Takes no space.
    fn wallpaper(&mut self, image: ImageId, size: impl Into<Vec2>);
    /// Lets the user move the window of the system by this area, for windows without a title
    /// bar. Call it before the widgets that lie in the area.
    fn window_handle(&mut self, area: Rect) -> Response;

    // ---- Over the window ----

    /// A panel in the middle that has to be dealt with first. Shows while `open` is true.
    fn modal<R>(
        &mut self,
        name: impl Hash,
        open: &mut bool,
        width: f32,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R>;
    /// A question with buttons, of which the last is the suggested one. Returns the clicked
    /// one and closes.
    fn alert(
        &mut self,
        open: &mut bool,
        title: &str,
        message: &str,
        buttons: &[&str],
    ) -> Option<usize>;
    /// A panel that rises from the bottom. Shows while `open` is true.
    fn sheet<R>(
        &mut self,
        name: impl Hash,
        open: &mut bool,
        size: impl Into<Vec2>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R>;

    // ---- Drag and drop ----

    /// Makes content draggable. `key` stays the same when the item moves to another list.
    fn drag_source<T: 'static>(
        &mut self,
        key: impl Hash,
        payload: T,
        content: impl FnMut(&mut Ui),
    ) -> Response;
    /// A region that takes values of one type. Returns the one that was dropped.
    fn drop_zone<T: 'static, R>(
        &mut self,
        key: impl Hash,
        min_size: impl Into<Vec2>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> (R, Option<T>);
    /// A list that can be dragged into another order, which the response tells. Equal
    /// items need something that tells them apart.
    fn reorder<T: Hash>(
        &mut self,
        key: impl Hash,
        items: &mut Vec<T>,
        content: impl FnMut(&mut Ui, &T),
    ) -> Response;
}

impl sealed::Sealed for Ui<'_> {}

impl Widgets for Ui<'_> {
    fn label<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        say(self, &text.into(), self.ctx.theme.body(), self.surface.text(), Role::Label)
    }

    fn secondary<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        say(self, &text.into(), self.ctx.theme.body(), self.surface.secondary(), Role::Label)
    }

    fn caption<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        say(self, &text.into(), self.ctx.theme.caption(), self.surface.secondary(), Role::Label)
    }

    fn strong<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        let style = semibold(self.ctx.theme.body_size);
        say(self, &text.into(), style, self.surface.text(), Role::Label)
    }

    fn heading<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        let since = self.ctx.described();
        let (style, ink) = (self.ctx.theme.title(), self.surface.text());
        let r = say(self, &text.into(), style, ink, Role::Heading);
        set_level(self, since, 1);
        r
    }

    fn subheading<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        let style = self.ctx.theme.heading(17.0).weight(Weight::Semibold);
        let since = self.ctx.described();
        let r = say(self, &text.into(), style, self.surface.text(), Role::Heading);
        set_level(self, since, 2);
        r
    }

    fn link<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        self.text_button(text)
    }

    fn text_button<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        button::link(self, &text.into())
    }

    fn hyperlink<'t>(&mut self, text: impl Into<Text<'t>>, url: &str) -> Response {
        let r = self.text_button(text);
        if r.clicked {
            self.ctx.open_url(url);
        }
        r
    }

    fn copyable<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        exchange::copyable(self, &text.into())
    }

    fn keys<S: AsRef<str>>(&mut self, keys: &[S]) -> Response {
        exchange::keys(self, keys)
    }

    fn markdown<'t>(&mut self, text: impl Into<Text<'t>>) {
        if let Some(address) = crate::Markdown::new(text).show(self) {
            self.ctx.open_url(address);
        }
    }

    fn button<'t>(&mut self, label: impl Into<Text<'t>>) -> Response {
        self.add(Button::new(label))
    }

    fn prominent_button<'t>(&mut self, label: impl Into<Text<'t>>) -> Response {
        self.add(Button::new(label).prominent())
    }

    fn icon_button(&mut self, icon: Icon) -> Response {
        self.add(Button::icon_only(icon))
    }

    fn button_group(&mut self, items: &[(Icon, &str)]) -> Option<usize> {
        button::button_group(self, items)
    }

    fn split_button(&mut self, icon: Icon, items: &[(Icon, Color)]) -> Option<usize> {
        button::split_button(self, icon, items)
    }

    fn slider<'t, T: Number>(
        &mut self,
        name: impl Into<Text<'t>>,
        value: &mut T,
        range: RangeInclusive<T>,
    ) -> Response {
        self.add(Slider::new(name.into(), value, range))
    }

    fn stepper<'t, T: Number>(
        &mut self,
        name: impl Into<Text<'t>>,
        value: &mut T,
        range: RangeInclusive<T>,
    ) -> Response {
        self.add(Stepper::new(name.into(), value, range))
    }

    fn toggle<'t>(&mut self, label: impl Into<Text<'t>>, on: &mut bool) -> Response {
        self.add(Toggle::new(label.into(), on))
    }

    fn checkbox<'t>(&mut self, label: impl Into<Text<'t>>, on: &mut bool) -> Response {
        choice::checkbox(self, &label.into(), on)
    }

    fn radio<'t, T: PartialEq>(
        &mut self,
        label: impl Into<Text<'t>>,
        value: &mut T,
        option: T,
    ) -> Response {
        let mut r = choice::radio(self, &label.into(), *value == option);
        if r.clicked && *value != option {
            *value = option;
            r.changed = true;
        }
        r
    }

    fn segmented<S: AsRef<str>>(&mut self, selected: &mut usize, labels: &[S]) -> Response {
        self.add(Segmented::new(selected, labels))
    }

    fn combo<'t, S: AsRef<str>>(
        &mut self,
        name: impl Into<Text<'t>>,
        selected: &mut usize,
        options: &[S],
    ) -> Response {
        self.combo_sized(name, selected, options, 180.0)
    }

    fn combo_sized<'t, S: AsRef<str>>(
        &mut self,
        name: impl Into<Text<'t>>,
        selected: &mut usize,
        options: &[S],
        width: f32,
    ) -> Response {
        popup::combo(self, &name.into(), selected, options, width)
    }

    fn color_picker<'t>(&mut self, name: impl Into<Text<'t>>, color: &mut Color) -> Response {
        self.add(ColorPicker::new(name.into(), color))
    }

    fn text_field<'t>(&mut self, hint: impl Into<Text<'t>>, text: &mut String) -> Response {
        self.add(TextField::new(hint.into(), text))
    }

    fn chip<'t>(&mut self, label: impl Into<Text<'t>>, on: &mut bool) -> Response {
        let mut r = self.add(Chip::new(label).selected(*on));
        if r.clicked {
            *on = !*on;
            r.changed = true;
        }
        r
    }

    fn search_field<'t>(&mut self, hint: impl Into<Text<'t>>, text: &mut String) -> Response {
        self.add(TextField::new(hint.into(), text).search())
    }

    fn menu<'t, R>(
        &mut self,
        label: impl Into<Text<'t>>,
        items: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        MenuButton::new(label).show(self, items)
    }

    fn item<'t>(&mut self, label: impl Into<Text<'t>>) -> Response {
        self.add(MenuItem::new(label))
    }

    fn close_popover(&mut self) {
        popup::close_shown(self);
    }

    fn nav_list<S: AsRef<str>>(&mut self, selected: &mut usize, rows: &[(Icon, S)]) -> Response {
        show::nav_list(self, selected, rows)
    }

    fn tab_bar<S: AsRef<str>>(&mut self, selected: &mut usize, tabs: &[(Icon, S)]) -> Response {
        self.add(TabBar::new(selected, tabs))
    }

    fn breadcrumbs<S: AsRef<str>>(&mut self, names: &[S]) -> Option<usize> {
        navigate::breadcrumbs(self, names)
    }

    fn pagination(&mut self, page: &mut usize, count: usize) -> Response {
        navigate::pagination(self, page, count)
    }

    fn steps<S: AsRef<str>>(&mut self, labels: &[S], current: usize) -> Response {
        navigate::steps(self, labels, current)
    }

    fn badge<'t>(&mut self, text: impl Into<Text<'t>>) -> Response {
        self.add(Badge::new(text))
    }

    fn skeleton(&mut self, size: impl Into<Vec2>, corners: impl Into<Corners>) -> Response {
        status::skeleton(self, size.into(), corners.into())
    }

    fn progress(&mut self, value: f32) -> Response {
        let name = self.ctx.theme.words.progress;
        self.add(Progress::new(name, value))
    }

    fn gauge<'t>(&mut self, label: impl Into<Text<'t>>, value: f32) -> Response {
        self.add(Gauge::new(label, value))
    }

    fn spinner(&mut self) -> Response {
        self.add(Spinner::new())
    }

    fn toast(&mut self, text: impl Into<String>) {
        toast::toast(self.ctx, None, text);
    }

    fn toast_with(&mut self, icon: Icon, text: impl Into<String>) {
        toast::toast(self.ctx, Some(icon), text);
    }

    fn flow(&mut self, count: usize, content: impl FnMut(&mut Ui, usize)) -> Rect {
        navigate::flow(self, count, content)
    }

    fn separator(&mut self) {
        show::separator(self);
    }

    fn divider<'t>(&mut self, text: impl Into<Text<'t>>) {
        show::divider(self, &text.into());
    }

    fn facts<N: AsRef<str>, V: AsRef<str>>(&mut self, facts: &[(N, V)]) {
        rows::facts(self, facts);
    }

    fn card<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        card::card(self, content)
    }

    fn section<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        card::section(self, &title.into(), content)
    }

    fn glass_card<R>(
        &mut self,
        material: Material,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        card::glass_card(self, material, content)
    }

    fn setting<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        controls: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        Setting::new(title).show(self, controls)
    }

    fn collapsing<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        fold::collapsing(self, &title.into(), false, content)
    }

    fn collapsing_open<'t, R>(
        &mut self,
        title: impl Into<Text<'t>>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        fold::collapsing(self, &title.into(), true, content)
    }

    fn selectable<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> R {
        crate::select::selectable(self, content)
    }

    fn scroll<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> R {
        Scroll::vertical().show(self, content)
    }

    fn table<H: AsRef<str>, C: AsRef<str>, W: AsRef<[C]>>(&mut self, header: &[H], rows: &[W]) {
        show::table(self, header, rows);
    }

    fn image(
        &mut self,
        image: ImageId,
        size: impl Into<Vec2>,
        corners: impl Into<Corners>,
    ) -> Response {
        show::image(self, image, size.into(), corners.into())
    }

    fn wallpaper(&mut self, image: ImageId, size: impl Into<Vec2>) {
        card::cover(self, self.area(), image, size.into());
    }

    fn window_handle(&mut self, area: Rect) -> Response {
        let id = self.name("window handle");
        float::window_handle(self, id, area)
    }

    fn modal<R>(
        &mut self,
        name: impl Hash,
        open: &mut bool,
        width: f32,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        dialog::modal(self, name, open, width, content)
    }

    fn alert(
        &mut self,
        open: &mut bool,
        title: &str,
        message: &str,
        buttons: &[&str],
    ) -> Option<usize> {
        dialog::alert(self, open, title, message, buttons)
    }

    fn sheet<R>(
        &mut self,
        name: impl Hash,
        open: &mut bool,
        size: impl Into<Vec2>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        dialog::sheet(self, name, open, size.into(), content)
    }

    fn drag_source<T: 'static>(
        &mut self,
        key: impl Hash,
        payload: T,
        content: impl FnMut(&mut Ui),
    ) -> Response {
        drag::drag_source(self, Id::new("drag source").with(key), payload, content)
    }

    fn drop_zone<T: 'static, R>(
        &mut self,
        key: impl Hash,
        min_size: impl Into<Vec2>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> (R, Option<T>) {
        drag::drop_zone(self, key, min_size.into(), content)
    }

    fn reorder<T: Hash>(
        &mut self,
        key: impl Hash,
        items: &mut Vec<T>,
        content: impl FnMut(&mut Ui, &T),
    ) -> Response {
        drag::reorder(self, key, items, content)
    }
}

/// More to do with the response of a widget.
///
/// Only [`Response`] has it, and it gets more methods with new versions.
pub trait ResponseExt: sealed::Sealed {
    /// Shows a name once the pointer rested on the widget.
    fn tooltip(self, ui: &mut Ui, text: &str) -> Self;

    /// Whether Enter was pressed in a text field in this frame. The field then keeps the
    /// focus, so that one can go on typing.
    fn submitted(&self, ui: &mut Ui) -> bool;

    /// Opens a menu when the widget is clicked with the secondary button.
    fn context_menu<R>(&self, ui: &mut Ui, items: impl FnOnce(&mut Ui) -> R) -> Option<R>;

    /// Opens a bubble next to the widget when that is clicked, with anything in it. A click
    /// elsewhere or on the widget, Escape and `ui.close_popover()` close it.
    fn popover<R>(&self, ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui) -> R) -> Option<R>;

    /// Shows a card next to the widget while the pointer rests on it, with anything in it. The
    /// pointer can go over to the card, and the focus of the keyboard shows it as well.
    fn hover_card<R>(
        &self,
        ui: &mut Ui,
        width: f32,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R>;

    /// Lets the user pull files out of the window with this widget, to a folder or into another program, which gets
    /// copies of them. `files` is asked when that begins. Returns whether it began in this frame.
    ///
    /// Windows and macOS can do it. Elsewhere, and when one of the files is not there, nothing happens.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{ResponseExt, Widgets};
    ///
    /// fn page(ui: &mut Ui, report: &std::path::Path) {
    ///     ui.button("Report").drag_files(ui, || [report]);
    /// }
    /// ```
    #[cfg(feature = "drag-files")]
    fn drag_files<P: Into<std::path::PathBuf>, L: IntoIterator<Item = P>>(
        &self,
        ui: &mut Ui,
        files: impl FnOnce() -> L,
    ) -> bool;
}

impl sealed::Sealed for Response {}

impl ResponseExt for Response {
    fn tooltip(self, ui: &mut Ui, text: &str) -> Self {
        tooltip::tooltip(ui, &self, text);
        self
    }

    fn submitted(&self, ui: &mut Ui) -> bool {
        let frame = ui.ctx.frame();
        let now = ui.ctx.try_get::<u64>(field::submitted_key(self.id)) == Some(frame);
        if now {
            ui.ctx.set_focus(Some(self.id));
        }
        now
    }

    #[cfg(feature = "drag-files")]
    fn drag_files<P: Into<std::path::PathBuf>, L: IntoIterator<Item = P>>(
        &self,
        ui: &mut Ui,
        files: impl FnOnce() -> L,
    ) -> bool {
        /// How far the pointer moves until it is no click any more.
        const PULL: f32 = 6.0;
        let input = &ui.ctx.input;
        let far = input.pointer.is_some_and(|p| p.distance(input.press_origin) > PULL);
        // A finger scrolls.
        if !self.held || !far || ui.ctx.has_finger() {
            return false;
        }
        let files: Vec<_> = files().into_iter().map(Into::into).collect();
        let begins = !files.is_empty();
        ui.ctx.drag_files(files);
        begins
    }

    fn context_menu<R>(&self, ui: &mut Ui, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        popup::context_menu(ui, self, 200.0, items)
    }

    fn popover<R>(&self, ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        popup::popover(ui, self, width, content)
    }

    fn hover_card<R>(
        &self,
        ui: &mut Ui,
        width: f32,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        hover::hover_card(ui, self, width, content)
    }
}
