//! The page of a browser that a program runs in.

use std::sync::Arc;

use alovira_wgpu::{Gpu, wgpu};
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlCanvasElement, HtmlElement};
use winit::platform::web::WindowExtWebSys;
use winit::window::Window;

use super::picture::Picture;
use super::shown::Shown;
use super::window::card_of;
use super::{Error, ErrorKind, Message};
use crate::Options;

/// The canvas that a page can have for the program. Without one it fills the page.
const NAME: &str = "alovira";

/// How the canvas lies in a page that has none of its own for it.
const WHOLE: [(&str, &str); 6] = [
    ("position", "fixed"),
    ("inset", "0"),
    ("width", "100%"),
    ("height", "100%"),
    ("outline", "none"),
    ("touch-action", "none"),
];

fn document() -> Option<Document> {
    web_sys::window()?.document()
}

/// Shows what goes wrong where developers look for it. Otherwise a panic only stops the page.
pub fn tell_panics() {
    std::panic::set_hook(Box::new(|what| note(&what.to_string())));
}

fn note(text: &str) {
    web_sys::console::error_1(&text.into());
}

/// The canvas to draw into: the one that the page has for the program, or a new one that fills the page.
pub fn canvas(title: &str) -> Option<HtmlCanvasElement> {
    let document = document()?;
    if let Some(own) = document.get_element_by_id(NAME) {
        return own.dyn_into().ok();
    }
    let new: HtmlCanvasElement = document.create_element("canvas").ok()?.dyn_into().ok()?;
    let style = new.style();
    // A browser that does not know one of them shows the program anyway.
    WHOLE.iter().for_each(|(name, value)| _ = style.set_property(name, value));
    document.set_title(title);
    document.body()?.append_child(&new).ok()?;
    Some(new)
}

/// Gives the canvas a name, which is also the one of the page if it has nothing else.
pub fn set_title(window: &Window, title: &str) {
    let Some(canvas) = window.canvas() else { return };
    _ = canvas.set_attribute("aria-label", title);
    if canvas.id() != NAME
        && let Some(document) = document()
    {
        document.set_title(title);
    }
}

/// Tells the user why there is nothing to see, in the place of the canvas.
pub fn show_error(window: Option<&Window>, e: &Error) {
    note(&format!("alovira: {e}"));
    let show = || {
        let text = document()?.create_element("p").ok()?.dyn_into::<HtmlElement>().ok()?;
        text.set_text_content(Some(&match e.kind() {
            ErrorKind::GraphicsCard => "This program draws with WebGPU, which this browser does not have or \
                                        does not allow here. Another browser, or a newer one, may help."
                .into(),
            _ => format!("This program cannot run here: {e}"),
        }));
        text.set_attribute("role", "alert").ok()?;
        text.style().set_property("padding", "1em").ok()?;
        let canvas = window?.canvas()?;
        canvas.style().set_property("display", "none").ok()?;
        canvas.parent_node()?.insert_before(&text, Some(&canvas)).ok()
    };
    _ = show();
}

/// Opens the graphics card for a window. A page cannot wait for it, so `tell` gets it later.
pub fn open_picture(
    instance: wgpu::Instance,
    window: Arc<Window>,
    o: &Options,
    tell: impl Fn(Message) + 'static,
) {
    let (power, card, kind) = (o.power, card_of(&window), (o.vsync, o.quality, o.see_through));
    wasm_bindgen_futures::spawn_local(async move {
        let open = Gpu::for_window(instance, window.clone(), power, card, false).await;
        let picture = open.map_err(Error::from).and_then(|(surface, gpu)| {
            Picture::new(surface, gpu, window.inner_size(), kind).map(Box::new)
        });
        tell(Message::Opened(picture));
    });
}

impl Shown {
    /// Whether its first frame still waits for the graphics card.
    pub fn is_opening(&self) -> bool {
        self.window.is_some()
    }
}
