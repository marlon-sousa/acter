//! Experiment rig (not product code): when a far end's first bytes, first drawn line and first
//! OSC 133 marker arrive, measured from the spawn, with the shell's setup line sent the way the
//! session sends it: once the engine has drawn a line.
//!
//! Usage:
//!   cargo run -p acter-transports --example cold_start -- <seconds> <shell> <program> [args...]

use std::time::{Duration, Instant};

use acter_core::{TerminalEngine, TerminalItem, Transport};
use acter_shells::setup_for;
use acter_term::AlacrittyEngine;
use acter_transports::LocalPty;
use tokio::sync::mpsc::channel;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("usage: cold_start <seconds> <shell> <program> [args...]");
        std::process::exit(2);
    }
    let seconds: u64 = args[0].parse().expect("seconds");
    let setup = setup_for(Some(&args[1])).map(|setup| setup.line);
    let program = args[2].clone();
    let extra: Vec<&str> = args[3..].iter().map(String::as_str).collect();

    let (columns, lines) = (100u16, 30u16);
    let start = Instant::now();
    let mut pty = LocalPty::spawn(&program, &extra, &[], columns, lines)
        .unwrap_or_else(|why| panic!("could not spawn {program}: {why}"));
    let (sender, mut receiver) = channel::<Vec<u8>>(256);
    pty.start(sender);
    let mut engine = AlacrittyEngine::new(columns, lines);

    let mut setup = setup;
    let mut first_byte = None;
    let mut first_line = None;
    let mut sent = None;
    let mut first_marker = None;
    let deadline = start + Duration::from_secs(seconds);
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let Ok(Some(bytes)) = tokio::time::timeout(left, receiver.recv()).await else {
            break;
        };
        let at = start.elapsed().as_millis();
        first_byte.get_or_insert(at);
        println!(
            "{at:>6} ms read {:>5} bytes {:?}",
            bytes.len(),
            preview(&bytes)
        );
        for item in engine.advance(&bytes) {
            match &item {
                TerminalItem::Line { text, .. } => {
                    first_line.get_or_insert(at);
                    println!("{at:>6} ms   line {text:?}");
                }
                TerminalItem::Marker(marker) => {
                    first_marker.get_or_insert(at);
                    println!("{at:>6} ms   marker {marker:?}");
                }
                TerminalItem::ScreenChanged(screen) => println!("{at:>6} ms   screen {screen:?}"),
            }
        }
        let replies = engine.take_replies();
        if !replies.is_empty() {
            pty.write(&replies).expect("write replies");
        }
        if first_line.is_some()
            && let Some(line) = setup.take()
        {
            pty.write(format!("{line}\r").as_bytes())
                .expect("write setup");
            sent = Some(start.elapsed().as_millis());
            println!("{:>6} ms SENT setup line", sent.unwrap_or_default());
        }
    }
    println!(
        "===== first byte {first_byte:?} ms, first line {first_line:?} ms, setup sent {sent:?} ms, first marker {first_marker:?} ms"
    );
}

fn preview(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let short: String = text.chars().take(120).collect();
    short.escape_debug().to_string()
}
