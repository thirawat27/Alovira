//! Small apps made with Alovira, one per page.
//!
//! `cargo run --release -p showcase` opens the window.
//! `cargo run --release -p showcase -- --float` shows a small piece that floats on the desktop.
//! `cargo run --release -p showcase -- --capture DIR` saves pictures of every page instead.
//! `cargo run --release -p showcase -- --capture DIR styles` saves only those of the styles, or of the
//! `waterworks`, the `cinema`, the `pieces` or the pages from right to left, which are `mirrored`.
//! `cargo run --release -p showcase -- --check [PAGE]` tells what cannot be read or hit.
//! `cargo run --release -p showcase -- --film DIR [SCENE]` films them in use, with `ffmpeg`.
//! `cargo run --release -p showcase -- --reel DIR [CHAPTER]` films all of it as one long film.
//! `cargo run --release -p showcase -- --bench FILE [4k]` measures what they cost.
//! `python .github/window.py PROGRAM` checks a real window of it with `--window`.

mod apps;
mod art;
mod bench;
mod capture;
mod check;
mod film;
mod shell;
mod window;

use alovira::App;

fn main() {
    let mut args = std::env::args().skip(1);
    let result: Result<(), Box<dyn std::error::Error>> = match args.next().as_deref() {
        None => App::new("Alovira showcase")
            .size(1180.0, 800.0)
            .min_size(760.0, 600.0)
            .run_program(shell::Showcase::default())
            .map_err(Into::into),
        Some("--float") => apps::focus::on_the_desktop().map_err(Into::into),
        Some("--capture") => {
            let folder = args.next().unwrap_or_else(|| "captures".into());
            capture::run(folder.as_ref(), args.next().as_deref())
        }
        Some("--film") => {
            let folder = args.next().unwrap_or_else(|| "films".into());
            film::run(folder.as_ref(), args.next().as_deref())
        }
        Some("--reel") => {
            let folder = args.next().unwrap_or_else(|| "films".into());
            film::run_reel(folder.as_ref(), args.next().as_deref())
        }
        Some("--bench") => {
            let file = args.next().unwrap_or_else(|| "bench.txt".into());
            let large = args.next().as_deref() == Some("4k");
            let size = if large { (3840, 2160, 2.0) } else { (1770, 1200, 1.5) };
            bench::run(file.as_ref(), size)
        }
        Some("--check") => check::run(args.next().as_deref()),
        Some("--window") => {
            let losses = args.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            window::run(losses, args.next().as_deref() != Some("stay"))
        }
        Some(other) => {
            let known = "--float, --capture DIR, --film DIR, --reel DIR, --bench FILE, --check [PAGE] or --window";
            Err(format!("unknown option {other}; use {known}").into())
        }
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
