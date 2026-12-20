//! Small apps made with Alovira, one per page.
//!
//! `cargo run --release -p showcase` opens the window.
//! `cargo run --release -p showcase -- --capture DIR` saves pictures of every page instead.

mod apps;
mod art;
mod capture;
mod shell;

use alovira::App;

fn main() {
    let mut args = std::env::args().skip(1);
    let result: Result<(), Box<dyn std::error::Error>> = match args.next().as_deref() {
        None => App::new("Alovira showcase")
            .size(1180.0, 800.0)
            .min_size(760.0, 600.0)
            .run_program(shell::Showcase::default())
            .map_err(Into::into),
        Some("--capture") => {
            capture::run(args.next().unwrap_or_else(|| "captures".into()).as_ref())
        }
        Some(other) => Err(format!("unknown option {other}; use --capture DIR").into()),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
