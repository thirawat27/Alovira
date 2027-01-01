//! Where a page or a phone takes text from.
//!
//! A browser only gives a keyboard to phones, and the words of input methods, where it knows that text is
//! written. A canvas is no such place. So a field that nobody sees lies at the caret and has the focus for as
//! long as somebody writes. What it gets goes to the program, and it stays empty itself.

#[cfg(any(test, all(target_os = "android", feature = "android")))]
mod mirror;
#[cfg(all(target_os = "android", feature = "android"))]
mod phone;

#[cfg(target_family = "wasm")]
pub use self::page::{Listener, Typing};
#[cfg(all(target_os = "android", feature = "android"))]
pub use self::phone::Typing;

/// The byte of a place in a text that a browser or Android counts in units of UTF-16.
fn byte_at(text: &str, units: usize) -> usize {
    let mut left = units;
    let part = text.chars().take_while(|c| {
        let fits = left >= c.len_utf16();
        left = left.saturating_sub(c.len_utf16());
        fits
    });
    part.map(char::len_utf8).sum()
}

#[cfg(target_family = "wasm")]
mod page {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::Arc;

    use alovira_core::Rect;
    use alovira_core::input::{Event, Key};
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{
        ClipboardEvent, EventTarget, FocusEvent, FocusOptions, HtmlCanvasElement, HtmlElement,
        HtmlTextAreaElement, InputEvent, KeyboardEvent, KeyboardEventInit,
    };
    use winit::platform::web::WindowExtWebSys;
    use winit::window::Window;

    use super::byte_at;

    /// How the field lies in the page. Phones zoom into a field with smaller letters.
    const LOOK: [(&str, &str); 14] = [
        ("position", "fixed"),
        ("width", "1px"),
        ("margin", "0"),
        ("padding", "0"),
        ("border", "0"),
        ("outline", "none"),
        ("resize", "none"),
        ("overflow", "hidden"),
        ("opacity", "0"),
        ("font-size", "16px"),
        ("line-height", "1"),
        ("white-space", "pre"),
        ("pointer-events", "none"),
        ("caret-color", "transparent"),
    ];

    /// The program shows what is written, and corrects nothing.
    const HABITS: [(&str, &str); 4] = [
        ("autocapitalize", "off"),
        ("autocomplete", "off"),
        ("autocorrect", "off"),
        ("spellcheck", "false"),
    ];

    /// Something that listens until it is dropped.
    pub struct Listener {
        to: EventTarget,
        name: &'static str,
        what: Closure<dyn FnMut(web_sys::Event)>,
    }

    impl Listener {
        /// Hears of it before others that listen at the same place.
        pub fn new<E: JsCast>(
            to: &EventTarget,
            name: &'static str,
            tell: impl Fn(E) + 'static,
        ) -> Self {
            let what = Closure::new(move |e: web_sys::Event| tell(e.unchecked_into()));
            // It never fails for a function.
            _ = to.add_event_listener_with_callback_and_bool(
                name,
                what.as_ref().unchecked_ref(),
                true,
            );
            Self { to: to.clone(), name, what }
        }
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            _ = self.to.remove_event_listener_with_callback_and_bool(
                self.name,
                self.what.as_ref().unchecked_ref(),
                true,
            );
        }
    }

    struct Field {
        canvas: HtmlCanvasElement,
        field: HtmlTextAreaElement,
        /// The program has a caret.
        wanted: Cell<bool>,
        /// The field has the focus in the place of the canvas.
        on: Cell<bool>,
        /// An input method is at work.
        composing: Cell<bool>,
        /// What the program has not taken yet.
        new: RefCell<Vec<Event>>,
        wake: Box<dyn Fn()>,
    }

    impl Field {
        fn push(&self, e: Event) {
            self.new.borrow_mut().push(e);
            (self.wake)();
        }

        /// Hands over what is in the field, and empties it.
        fn hand_over(&self) {
            let text = self.field.value();
            if self.composing.replace(false) {
                self.push(Event::Compose(String::new(), None));
            }
            if text.is_empty() {
                return;
            }
            self.field.set_value("");
            for (i, line) in text.split('\n').enumerate() {
                if i > 0 {
                    self.push(Event::Key(Key::Enter));
                }
                if !line.is_empty() {
                    self.push(Event::Text(line.into()));
                }
            }
        }

        fn focus(&self) {
            let quietly = FocusOptions::new();
            quietly.set_prevent_scroll(true);
            // It only fails when the page is going away.
            _ = self.field.focus_with_options(&quietly);
        }

        /// Whether the canvas can have the focus. It gives it away at every press otherwise, and the
        /// keyboard of a phone would go and come.
        fn let_canvas_focus(&self, on: bool) {
            // A screen reader only needs to know the field that has the focus.
            _ = if on {
                _ = self.field.set_attribute("aria-hidden", "true");
                self.canvas.set_attribute("tabindex", "0")
            } else {
                _ = self.field.remove_attribute("aria-hidden");
                self.canvas.remove_attribute("tabindex")
            };
        }

        /// Takes the focus from the canvas, and never from something else in the page.
        fn take_focus(&self) {
            if self.wanted.get() && !self.on.get() && has_focus(&self.canvas) {
                self.on.set(true);
                self.focus();
                self.let_canvas_focus(false);
            }
        }

        fn give_focus_back(&self) {
            self.hand_over();
            if self.on.replace(false) {
                self.let_canvas_focus(true);
                if has_focus(&self.field) {
                    _ = self.canvas.focus();
                }
            }
        }

        /// Keys do in the field what they do on the canvas, except for those that the browser makes a text of.
        fn key(&self, e: &KeyboardEvent) {
            /// What a browser says instead of a key that an input method takes.
            const TAKEN: u32 = 229;
            let unknown = ["Dead", "Process", "Unidentified"].contains(&e.key().as_str());
            if e.is_composing() || e.key_code() == TAKEN || unknown {
                return;
            }
            let same = KeyboardEventInit::new();
            same.set_key(&e.key());
            same.set_code(&e.code());
            same.set_location(e.location());
            same.set_repeat(e.repeat());
            same.set_ctrl_key(e.ctrl_key());
            same.set_shift_key(e.shift_key());
            same.set_alt_key(e.alt_key());
            same.set_meta_key(e.meta_key());
            same.set_cancelable(true);
            if let Ok(same) = KeyboardEvent::new_with_keyboard_event_init_dict(&e.type_(), &same)
                && self.canvas.dispatch_event(&same) == Ok(false)
            {
                e.prevent_default();
            }
        }

        /// The keyboard of a phone takes letters away, or ends a line, without a key.
        fn before_input(&self, e: &InputEvent) {
            if e.is_composing() {
                return;
            }
            let key = match e.input_type().as_str() {
                "deleteContentBackward" => Key::Backspace,
                "deleteContentForward" => Key::Delete,
                "insertLineBreak" | "insertParagraph" => Key::Enter,
                _ => return,
            };
            e.prevent_default();
            self.push(Event::Key(key));
        }

        fn input(&self, e: &InputEvent) {
            if e.is_composing() {
                let text = self.field.value();
                let units = self.field.selection_end().ok().flatten();
                let caret = units.map(|u| byte_at(&text, u as usize));
                self.composing.set(true);
                self.push(Event::Compose(text, caret));
            } else {
                self.hand_over();
            }
        }

        fn paste(&self, e: &ClipboardEvent) {
            e.prevent_default();
            let text = e.clipboard_data().and_then(|d| d.get_data("text").ok());
            if let Some(text) = text.filter(|t| !t.is_empty()) {
                self.push(Event::Paste(text));
            }
        }

        fn blur(&self, e: &FocusEvent) {
            self.hand_over();
            if e.related_target().as_ref() != Some(self.canvas.as_ref()) && self.on.replace(false) {
                self.let_canvas_focus(true);
                self.push(Event::Focus(false));
            }
        }

        /// It comes back by itself when the user looks at the page again.
        fn comes_back(&self) {
            if !self.on.replace(true) {
                self.let_canvas_focus(false);
                self.push(Event::Focus(true));
            }
        }
    }

    fn has_focus(e: &HtmlElement) -> bool {
        e.matches(":focus") == Ok(true)
    }

    /// The field that takes text for the program.
    pub struct Typing {
        field: Rc<Field>,
        _listeners: Vec<Listener>,
    }

    impl Typing {
        /// Puts the field next to the canvas. `wake` is called when there is something new.
        pub fn new(window: Arc<Window>, wake: impl Fn() + 'static) -> Option<Self> {
            let canvas = window.canvas()?;
            let made = canvas.owner_document()?.create_element("textarea").ok()?;
            let field: HtmlTextAreaElement = made.dyn_into().ok()?;
            // A browser that does not know one of them can still write.
            LOOK.iter().for_each(|(name, value)| _ = field.style().set_property(name, value));
            HABITS.iter().for_each(|(name, value)| _ = field.set_attribute(name, value));
            // Nobody gets there with the Tab key before the program has a caret.
            field.set_tab_index(-1);
            _ = field.set_attribute("aria-hidden", "true");
            canvas.parent_node()?.insert_before(&field, canvas.next_sibling().as_ref()).ok()?;
            let field = Rc::new(Field {
                canvas,
                field,
                wanted: Cell::new(false),
                on: Cell::new(false),
                composing: Cell::new(false),
                new: RefCell::default(),
                wake: Box::new(wake),
            });
            Some(Self { _listeners: listen(&field), field })
        }

        /// Follows the caret of the program, which is in points of the canvas.
        pub fn follow(&self, caret: Option<Rect>) {
            let f = &self.field;
            f.wanted.set(caret.is_some());
            let Some(r) = caret else { return f.give_focus_back() };
            // The list of an input method opens there.
            let (corner, style) = (f.canvas.get_bounding_client_rect(), f.field.style());
            let places = [
                ("left", corner.left() + f64::from(r.min.x)),
                ("top", corner.top() + f64::from(r.min.y)),
                ("height", f64::from(r.height().max(1.0))),
            ];
            places.iter().for_each(|(name, v)| _ = style.set_property(name, &format!("{v}px")));
            f.take_focus();
        }

        /// Tells screen readers what is written into.
        pub fn tell(&self, label: &str, value: Option<&str>) {
            let field = &self.field.field;
            _ = field.set_attribute("aria-label", label);
            _ = field.set_attribute("aria-description", value.unwrap_or_default());
        }

        /// The canvas got the focus, and the program may have a caret since before.
        pub fn canvas_has_focus(&self) {
            self.field.take_focus();
        }

        /// Whether the focus is here, so that the program still has it when the canvas has not.
        pub fn is_on(&self) -> bool {
            self.field.on.get()
        }

        /// What was written since the last time.
        pub fn take(&self) -> Vec<Event> {
            self.field.new.take()
        }
    }

    fn listen(f: &Rc<Field>) -> Vec<Listener> {
        fn on<E: JsCast>(
            (f, to): (&Rc<Field>, &EventTarget),
            name: &'static str,
            tell: impl Fn(&Field, &E) + 'static,
        ) -> Listener {
            let f = f.clone();
            Listener::new(to, name, move |e: E| tell(&f, &e))
        }
        let (field, canvas) = ((f, f.field.as_ref()), (f, f.canvas.as_ref()));
        vec![
            on(field, "keydown", Field::key),
            on(field, "keyup", Field::key),
            on(field, "beforeinput", Field::before_input),
            on(field, "input", Field::input),
            on(field, "compositionend", |f, _: &web_sys::Event| f.hand_over()),
            on(field, "paste", Field::paste),
            on(field, "blur", Field::blur),
            on(field, "focus", |f, _: &web_sys::Event| f.comes_back()),
            // A press may take the focus from what an input method still writes.
            on(canvas, "pointerdown", |f, _: &web_sys::Event| {
                if f.composing.get() {
                    f.hand_over();
                }
            }),
            // The user may have closed the keyboard of the phone, and taps the text to have it again.
            on(canvas, "pointerup", |f, _: &web_sys::Event| {
                if f.on.get() {
                    f.focus();
                }
            }),
        ]
    }

    impl Drop for Typing {
        fn drop(&mut self) {
            self.field.field.remove();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::byte_at;

    #[test]
    fn a_place_that_a_browser_tells_is_found_in_the_text() {
        let text = "aé日😀b";
        let places = [(0, 0), (1, 1), (2, 3), (3, 6), (5, 10), (6, 11), (99, 11)];
        for (units, byte) in places {
            assert_eq!(byte_at(text, units), byte, "{units}");
        }
        assert_eq!(byte_at(text, 4), 6, "the middle of a sign is its start");
        assert_eq!(byte_at("", 3), 0);
    }
}
