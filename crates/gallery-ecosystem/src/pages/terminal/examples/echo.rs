use std::thread;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_terminal::flume;
use zgui_terminal::transport::Channels;
use zgui_terminal::{TerminalConfig, TerminalProps};

const CSS: &str = include_str!("echo.css");

/// A peer that answers everything typed in capitals.
fn shouting_peer() -> Channels {
    // What the terminal writes, the peer reads; what the peer writes, the terminal draws.
    let (to_peer, from_terminal) = flume::unbounded::<Vec<u8>>();
    let (to_terminal, from_peer) = flume::unbounded::<Vec<u8>>();

    thread::spawn(move || {
        let banner = "Type here: it comes back in \x1b[1;35mcapitals\x1b[0m.\r\n\x1b[32m>\x1b[0m ";
        let _ = to_terminal.send(banner.as_bytes().to_vec());
        for bytes in from_terminal.iter() {
            let mut answer = Vec::new();
            for byte in bytes {
                match byte {
                    b'\r' => answer.extend_from_slice(b"\r\n\x1b[32m>\x1b[0m "),
                    0x7f => answer.extend_from_slice(b"\x08 \x08"),
                    other => answer.push(other.to_ascii_uppercase()),
                }
            }
            // The terminal is gone once its end of the channel is.
            if to_terminal.send(answer).is_err() {
                return;
            }
        }
    });

    Channels::new(to_peer, from_peer)
}

#[component]
pub fn TerminalEcho() -> impl IntoView {
    install_stylesheet("example-terminal-echo", CSS);
    let config = TerminalConfig {
        font_family: vec!["JetBrains Mono".to_owned(), "monospace".to_owned()],
        font_size: 13.0,
        padding: 12.0,
        ..TerminalConfig::default()
    };
    // gallery:hide-start
    let config = TerminalConfig {
        font_family: crate::mono::theme_mono_signal().get_untracked(),
        ..config
    };
    // gallery:hide-end

    view! {
        box(class = "term-echo") {
            Terminal(class = "term-echo__terminal", transport = shouting_peer(), config = config)
        }
    }
}
