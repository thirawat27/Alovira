//! Uses a program the way an agent does.

#![cfg(feature = "mcp")]

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};

use alovira_core::Ui;
use alovira_shell::{ErrorKind, Headless, Mcp};
use alovira_widgets::Widgets;

/// A port that nobody has at the moment.
fn free_port() -> u16 {
    let any = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).and_then(|l| l.local_addr());
    any.expect("there is a free port").port()
}

/// Sends a request, and returns all that comes back.
fn send(port: u16, body: &str) -> String {
    let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("it listens");
    let length = body.len();
    write!(
        s,
        "POST /mcp HTTP/1.1\r\nHost: localhost:{port}\r\nContent-Type: application/json\r\n\
         Content-Length: {length}\r\n\r\n{body}"
    )
    .expect("it reads");
    let mut all = String::new();
    s.read_to_string(&mut all).expect("it answers");
    all
}

fn call(port: u16, tool: &str, arguments: &str) -> String {
    let params = format!(r#"{{"name":"{tool}","arguments":{arguments}}}"#);
    send(port, &format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{params}}}"#))
}

/// Runs a small program without a window for as long as the test. `None` without a graphics card.
fn start() -> Option<u16> {
    let port = free_port();
    let (tell, ready) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Ok(mut h) = Headless::new(400, 300, 1.0) else {
            eprintln!("skipped: no graphics card");
            return;
        };
        let (mut name, mut greeted, mut volume) = (String::new(), None, 0.5);
        let mut program = |ui: &mut Ui| {
            ui.text_field("Your name", &mut name);
            ui.slider("Volume", &mut volume, 0.0..=1.0);
            if ui.button("Greet").clicked() {
                greeted = Some(name.clone());
            }
            if let Some(name) = &greeted {
                ui.label(format!("Hello {name}"));
            }
            if ui.button("Quit").clicked() {
                ui.ctx.command(alovira_core::context::Command::Close);
            }
        };
        _ = tell.send(());
        h.serve(&mut program, Mcp::new(port)).expect("the port is free");
    });
    ready.recv().ok()?;
    // It listens a moment later.
    for _ in 0..500 {
        if TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_ok() {
            return Some(port);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("it never listened");
}

#[test]
fn an_agent_sees_the_window_and_uses_it() {
    let Some(port) = start() else { return };
    let seen = call(port, "look", "{}");
    assert!(seen.starts_with("HTTP/1.1 200 OK\r\n"), "{seen}");
    assert!(seen.contains("400 x 300 points") && seen.contains(r#"Button \"Greet\""#), "{seen}");
    assert!(!seen.contains("Hello"), "{seen}");

    let seen = call(port, "type_text", r#"{"name":"Your name","text":"Ada ไทย"}"#);
    assert!(seen.contains("Ada ไทย") && seen.contains("focused"), "{seen}");
    let seen = call(port, "click", r#"{"name":"Greet"}"#);
    assert!(seen.contains("Hello Ada ไทย"), "the answer shows what the click did: {seen}");

    let seen = call(port, "press_key", r#"{"key":"Backspace","times":4}"#);
    assert!(seen.contains(r#""isError":false"#), "{seen}");
    let seen = call(port, "drag", r#"{"name":"Volume","to_x":399,"to_y":60}"#);
    assert!(seen.contains("= 1 of 0 to 1"), "{seen}");
    let seen = call(port, "screenshot", r#"{"scale":0.5}"#);
    assert!(seen.contains("image/png"), "{seen}");
    let wrong = call(port, "click", r#"{"name":"Nobody"}"#);
    assert!(wrong.contains(r#""isError":true"#) && wrong.contains("Nobody"), "{wrong}");
    let wrong = call(port, "look", r#"{"window":"other"}"#);
    assert!(wrong.contains(r#""isError":true"#), "{wrong}");

    call(port, "click", r#"{"name":"Quit"}"#);
    let gone = call(port, "look", "{}");
    assert!(gone.contains("has ended"), "{gone}");
}

#[test]
fn a_port_that_is_taken_is_an_error() {
    let Ok(mut h) = Headless::new(40, 30, 1.0) else { return };
    let taken = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("there is a free port");
    let port = taken.local_addr().expect("it has a port").port();
    let e = h.serve(&mut |_: &mut Ui| {}, Mcp::new(port)).expect_err("another one has it");
    assert_eq!(e.kind(), ErrorKind::Port);
}

#[test]
fn the_secret_stays_out_of_logs() {
    let shown = format!("{:?}", Mcp::new(7777).token("s3cret"));
    assert!(shown.contains("7777") && !shown.contains("s3cret"), "{shown}");
}
