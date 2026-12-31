//! Pictures of a map.

use alovira_core::{Context, ImageId};

use super::MapTile;
use crate::loader::Loader;

/// Gets the pictures of a [`Map`](super::Map) and keeps the last ones. Alovira brings no map and does
/// not go to the network on its own: a function of yours loads each picture, from a server or from
/// files. It runs on other threads, so it may take its time.
///
/// ```no_run
/// use alovira_widgets::MapTiles;
///
/// // Once, not in every frame.
/// let tiles = MapTiles::new(|tile| {
///     let path = format!("tiles/{}/{}/{}.rgba", tile.zoom, tile.x, tile.y);
///     // With the library `image` this would open a PNG file.
///     Some((256, 256, std::fs::read(path).ok()?))
/// });
/// ```
///
/// Read what the owner of a map server asks for before you use it. Most want the name of the program in
/// each request, that pictures are kept for some days, and [`Map::credit`](super::Map::credit).
pub struct MapTiles {
    pictures: Loader<MapTile>,
    deepest: u8,
}

/// Pictures that are kept. One with 256 pixels takes 256 KB.
const MOST: usize = 384;

impl MapTiles {
    /// Loads pictures with this function: their width, their height and the pixels as 8 bit RGBA, row by
    /// row. `None` when there is none, which is asked for again after some seconds.
    pub fn new(
        load: impl Fn(MapTile) -> Option<(u32, u32, Vec<u8>)> + Send + Sync + 'static,
    ) -> Self {
        let pictures = Loader::start(4, (MOST, usize::MAX), move |desk| desk.work(&load));
        Self { pictures, deepest: 19 }
    }

    /// The most detailed zoom that there are pictures for. Usually 19.
    pub fn deepest_zoom(mut self, zoom: u8) -> Self {
        self.deepest = zoom.min(24);
        self
    }

    /// Loads all pictures again. Call it from `images_lost`, or when they show something else now.
    pub fn reload(&mut self, ctx: &mut Context) {
        self.pictures.clear(ctx);
    }

    /// Whether pictures are being loaded right now.
    pub fn is_busy(&self) -> bool {
        self.pictures.is_busy()
    }

    pub(super) fn deepest(&self) -> u8 {
        self.deepest
    }

    pub(super) fn begin(&mut self, ctx: &mut Context) {
        self.pictures.begin(ctx);
    }

    pub(super) fn get(&mut self, ctx: &mut Context, tile: MapTile) -> Option<ImageId> {
        self.pictures.get(ctx, tile)
    }

    pub(super) fn peek(&mut self, tile: MapTile) -> Option<ImageId> {
        self.pictures.peek(tile)
    }

    pub(super) fn end(&mut self, ctx: &mut Context) {
        self.pictures.end(ctx);
    }
}

impl std::fmt::Debug for MapTiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapTiles").field("deepest", &self.deepest).finish_non_exhaustive()
    }
}
