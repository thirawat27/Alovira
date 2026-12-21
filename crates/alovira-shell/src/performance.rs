//! Numbers about the last frames, and a file to follow them in.

use std::fs::File;
use std::io::Write;
use std::time::{Duration, Instant};

use alovira_core::context::Performance;
use alovira_core::input::{Event, Touch};
use alovira_wgpu::Stats;

/// What a frame is drawn for, and when that happened.
pub type Cause = Option<(&'static str, Instant)>;

/// Updates the numbers about the last frames.
pub fn record(p: &mut Performance, ui: Duration, encode: Duration, interval: f64, s: Stats) {
    let ms = |d: Duration| d.as_secs_f32() * 1000.0;
    let smooth = |old: f32, new: f32| if old == 0.0 { new } else { old * 0.9 + new * 0.1 };
    let interval = interval as f32 * 1000.0;
    *p = Performance {
        ui_ms: smooth(p.ui_ms, ms(ui)),
        encode_ms: smooth(p.encode_ms, ms(encode)),
        gpu_ms: s.gpu_ms,
        interval_ms: if interval == 0.0 { 0.0 } else { smooth(p.interval_ms, interval) },
        passes: s.passes,
        shapes: s.shapes,
        glass: s.glass,
        redrawn: s.redrawn,
        thrift: s.thrift,
    };
}

/// Writes a line about a frame.
pub fn trace(file: &mut File, time: f64, p: Performance, cause: Cause) {
    let gpu = p.gpu_ms.map_or("-".into(), |v| format!("{v:.2}"));
    let cause = cause.map_or(String::new(), |(name, t)| {
        format!(", {name} to present {:.1} ms", t.elapsed().as_secs_f32() * 1000.0)
    });
    // Tracing must not stop the program, not even when the disk is full.
    _ = writeln!(
        file,
        "t={time:.3} ui {:.2} encode {:.2} gpu {gpu} interval {:.1} ms, {} passes, {} kpx{cause}",
        p.ui_ms,
        p.encode_ms,
        p.interval_ms,
        p.passes,
        p.redrawn / 1000
    );
}

/// Writes a line about something other than a frame.
pub fn remark(file: &mut Option<File>, time: f64, what: &str) {
    if let Some(file) = file {
        _ = writeln!(file, "t={time:.3} {what}");
    }
}

/// How a frame calls the event that it is drawn for.
pub fn name_of(e: &Event) -> &'static str {
    match e {
        Event::PointerDown | Event::Touch(Touch::Down, _) => "press",
        Event::PointerUp | Event::Touch(Touch::Up, _) => "release",
        Event::PointerMoved(_) | Event::Touch(Touch::Moved, _) => "move",
        Event::Scroll(_) => "scroll",
        Event::Key(_) => "key",
        _ => "input",
    }
}
