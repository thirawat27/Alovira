//! What programs may name without the feature `unstable`. A line may only go with a major version.

#![allow(unused_imports)]

#[cfg(feature = "clipboard-images")]
use alovira::ClipboardImage;
use alovira::access::{AccessNode, AccessRequest, NumericValue, Role};
use alovira::context::{
    Command, Context, Cursor, FrameOutput, Look, NewWindow, Order, Performance, Repaint, Response,
    Sense, Viewport, Waker, WindowState,
};
use alovira::geometry::rounded_distance;
use alovira::input::{Event, Input, Key, Modifiers, Pinch, Touch};
use alovira::paint::{Glass, ImageId, Limits, Mask, Outline, Paint, Painter};
use alovira::prelude::*;
use alovira::text::{Mark, Span, TextEngine, TextLayout, TextLine, TextStyle, Weight};
use alovira::{
    Blend, ErrorKind, Headless, History, Layer, MapTile, MenuBar, Nodes, OnMap, Own, OwnIcon,
    Picture, Placed, Power, Press, Quality, Shadow, Sheet, Spring, SpringRect, SpringVec2, Stats,
    Store, Surface, Task, Tester, Text, ThemeProblem, TitleBarColors, TreeRows, popup, press,
    rubber, run, tinted_glass, toast,
};

/// Languages and looks of a program stay constants.
#[test]
fn what_may_grow_is_still_made_in_constants() {
    static OWN: Words = {
        let mut words = Words::ENGLISH;
        words.search = "Suchen";
        words
    };
    const ICE: Material = {
        let mut ice = Material::CLEAR;
        ice.blur = 1.5;
        ice
    };
    assert_eq!((OWN.search, OWN.close), ("Suchen", Words::ENGLISH.close));
    assert_eq!((ICE.blur, ICE.depth), (1.5, Material::CLEAR.depth));
}

/// Programs may keep these beyond a panic that they catch. What is inside of them must not change that.
#[test]
fn maps_stay_safe_to_use_after_a_panic() {
    use std::panic::{RefUnwindSafe, UnwindSafe};

    fn owned<T: UnwindSafe + RefUnwindSafe>() {}
    fn shared<T: RefUnwindSafe>() {}
    owned::<alovira::MapTiles>();
    shared::<alovira::Map<'_>>();
}
