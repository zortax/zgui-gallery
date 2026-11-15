//! A scripted program behind a terminal: no process, no pty, only a thread and two channels.
//!
//! The same shape is a kubernetes exec stream, an SSH channel or a test script: the terminal
//! writes what is typed into one channel, and draws whatever arrives on the other.

use std::thread;
use std::time::Duration;

use zgui_terminal::flume::{self, Receiver, Sender};
use zgui_terminal::transport::Channels;

/// What the program greets with and which prompt it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// Colours, glyphs and a short tour.
    Showcase,
    /// The palettes and nothing else, for a theme preview.
    Palette,
    /// A project shell for an IDE panel.
    Workspace,
}

impl Script {
    fn prompt(self) -> &'static str {
        match self {
            Script::Showcase | Script::Palette => {
                "\x1b[1;32mdemo\x1b[0m \x1b[1;34m~/zgui\x1b[0m \x1b[35m❯\x1b[0m "
            }
            Script::Workspace => {
                "\x1b[1;34m~/calc\x1b[0m \x1b[2mon\x1b[0m \x1b[1;35m main\x1b[0m \x1b[32m❯\x1b[0m "
            }
        }
    }
}

/// Starts the program on its own thread and answers with the transport that reaches it.
///
/// The thread ends when the terminal goes away: its channel closes and the next send fails.
pub fn start(script: Script) -> Channels {
    let (to_program, from_terminal) = flume::unbounded::<Vec<u8>>();
    let (to_terminal, from_program) = flume::unbounded::<Vec<u8>>();
    thread::spawn(move || run(script, &from_terminal, &to_terminal));
    Channels::new(to_program, from_program)
}

/// The program: a greeting, then a tiny line editor in front of a few commands.
fn run(script: Script, input: &Receiver<Vec<u8>>, output: &Sender<Vec<u8>>) {
    let out = |text: &str| output.send(text.as_bytes().to_vec()).is_ok();
    let greeting = match script {
        Script::Showcase => showcase(),
        Script::Palette => palette() + &glyphs() + "\r\n",
        Script::Workspace => workspace(),
    };
    if !out(&greeting) || !out(script.prompt()) {
        return;
    }

    let mut line: Vec<u8> = Vec::new();
    let mut escape = Escape::None;
    for bytes in input.iter() {
        for byte in bytes {
            // Arrow keys and friends arrive as escape sequences; this program ignores them.
            let inside = escape != Escape::None;
            escape = escape.step(byte);
            if inside || escape != Escape::None {
                continue;
            }
            let ok = match byte {
                b'\r' => {
                    let command = String::from_utf8_lossy(&line).trim().to_owned();
                    line.clear();
                    out("\r\n") && execute(&command, script, &out) && out(script.prompt())
                }
                // Backspace removes one whole character, however many bytes it took.
                0x7f | 0x08 => {
                    if line.is_empty() {
                        true
                    } else {
                        while line.pop().is_some_and(|b| b & 0xc0 == 0x80) {}
                        out("\x08 \x08")
                    }
                }
                0x03 => {
                    line.clear();
                    out("^C\r\n") && out(script.prompt())
                }
                0x0c => {
                    let typed = String::from_utf8_lossy(&line).into_owned();
                    out("\x1b[2J\x1b[H") && out(script.prompt()) && out(&typed)
                }
                byte if byte >= 0x20 => {
                    line.push(byte);
                    output.send(vec![byte]).is_ok()
                }
                _ => true,
            };
            if !ok {
                return;
            }
        }
    }
}

/// Where the line editor is inside an escape sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Escape {
    None,
    Started,
    Sequence,
}

impl Escape {
    fn step(self, byte: u8) -> Self {
        match (self, byte) {
            (Escape::None, 0x1b) => Escape::Started,
            (Escape::Started, b'[' | b'O') => Escape::Sequence,
            (Escape::Sequence, 0x40..=0x7e) | (Escape::Started, _) => Escape::None,
            (state, _) => state,
        }
    }
}

/// Runs one command line. Answers false once the terminal has gone.
fn execute(command: &str, script: Script, out: &dyn Fn(&str) -> bool) -> bool {
    let (name, rest) = command.split_once(' ').unwrap_or((command, ""));
    match (name, rest.trim()) {
        ("", _) => true,
        ("help", _) => out(HELP),
        ("colors" | "colours" | "palette", _) => out(&palette()),
        ("glyphs", _) => out(&glyphs()),
        ("clear", _) => out("\x1b[2J\x1b[H"),
        ("echo", text) => out(text) && out("\r\n"),
        ("ls", _) => out(LISTING),
        ("git", "status") => out(GIT_STATUS),
        ("cargo", "build" | "b") | ("build", _) => build(out),
        ("cargo", "test" | "t") => test(out),
        ("cargo", "run" | "r") => build(out) && out(RUN),
        ("whoami", _) => out("you\r\n"),
        ("exit", _) => {
            out("\x1b[2mThis program has no end; unmounting the view stops it.\x1b[0m\r\n")
        }
        _ if script == Script::Workspace && name == "cargo" => {
            out("\x1b[1;31merror\x1b[0m: no such command: `") && out(rest) && out("`\r\n")
        }
        _ => {
            out("\x1b[31mcommand not found:\x1b[0m ")
                && out(name)
                && out("  \x1b[2m(try \x1b[0mhelp\x1b[2m)\x1b[0m\r\n")
        }
    }
}

const HELP: &str = "\x1b[1mCommands\x1b[0m\r\n\
    \x20 \x1b[36mcolors\x1b[0m       the 16, 256 and truecolor palettes\r\n\
    \x20 \x1b[36mglyphs\x1b[0m       box drawing, blocks and powerline\r\n\
    \x20 \x1b[36mcargo build\x1b[0m  a build with a progress bar\r\n\
    \x20 \x1b[36mcargo test\x1b[0m   a test run\r\n\
    \x20 \x1b[36mls\x1b[0m, \x1b[36mgit status\x1b[0m, \x1b[36mecho\x1b[0m, \
    \x1b[36mclear\x1b[0m\r\n\
    \x1b[2mCtrl+C cancels the line, Ctrl+L clears the screen.\x1b[0m\r\n";

const LISTING: &str = "\x1b[1;34msrc\x1b[0m  \x1b[1;34mtarget\x1b[0m  Cargo.toml  Cargo.lock  \
    README.md  \x1b[1;32mrelease.sh\x1b[0m\r\n";

const GIT_STATUS: &str = "On branch \x1b[1mmain\x1b[0m\r\n\
    Changes not staged for commit:\r\n\
    \x20 \x1b[31mmodified:   src/eval.rs\x1b[0m\r\n\
    \x20 \x1b[31mmodified:   src/lexer.rs\x1b[0m\r\n\r\n\
    Untracked files:\r\n\
    \x20 \x1b[31mtheme.json\x1b[0m\r\n";

const RUN: &str = "\x1b[1;32m     Running\x1b[0m `target/debug/calc`\r\n\
    calc 0.3 — type an expression, or `quit`\r\n\
    > 2 * (3 + 4)\r\n= 14\r\n> 2 ^ 3 ^ 2\r\n= 512\r\n> quit\r\n";

/// The greeting of the showcase: a heading, the palettes and the glyphs.
fn showcase() -> String {
    let mut text = String::new();
    text.push_str(
        "\x1b[1mzgui-terminal\x1b[0m \x1b[2mover a pair of channels — no pty\x1b[0m\r\n\r\n",
    );
    text.push_str(&palette());
    text.push_str(&glyphs());
    text.push_str("\r\nType \x1b[1;36mhelp\x1b[0m, or try \x1b[1;36mcargo build\x1b[0m.\r\n\r\n");
    text
}

/// The greeting of the workspace shell.
fn workspace() -> String {
    "\x1b[2mcalc — a scripted shell. Try \x1b[0;36mcargo build\x1b[2m, \x1b[0;36mcargo test\x1b[2m \
     or \x1b[0;36mgit status\x1b[2m.\x1b[0m\r\n"
        .to_owned()
}

/// The sixteen named colours, the 256-colour cube and a truecolor ramp.
fn palette() -> String {
    let mut text = String::new();
    let names = [
        "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
    ];
    text.push_str("\x1b[2m16 colours\x1b[0m\r\n");
    for bright in [false, true] {
        for (index, name) in names.iter().enumerate() {
            let code = if bright { 90 + index } else { 30 + index };
            text.push_str(&format!("\x1b[{code}m{name:<9}\x1b[0m"));
        }
        text.push_str("\r\n");
    }
    for bright in [false, true] {
        for index in 0..8 {
            let code = if bright { 100 + index } else { 40 + index };
            text.push_str(&format!("\x1b[{code}m         \x1b[0m"));
        }
        text.push_str("\r\n");
    }

    text.push_str("\x1b[2m256 colours\x1b[0m\r\n");
    for row in 0..6 {
        for column in 0..36 {
            let index = 16 + row * 36 + column;
            text.push_str(&format!("\x1b[48;5;{index}m  "));
        }
        text.push_str("\x1b[0m\r\n");
    }
    for index in 232..256 {
        text.push_str(&format!("\x1b[48;5;{index}m   "));
    }
    text.push_str("\x1b[0m\r\n");

    text.push_str("\x1b[2mtruecolor\x1b[0m\r\n");
    for column in 0..72 {
        let (r, g, b) = hue(column as f32 / 72.0);
        text.push_str(&format!("\x1b[48;2;{r};{g};{b}m "));
    }
    text.push_str("\x1b[0m\r\n\r\n");
    text
}

/// Box drawing, block elements and powerline separators, drawn by the terminal itself.
fn glyphs() -> String {
    [
        "\x1b[36m╭──────────────┬───────────────╮\x1b[0m   \x1b[33m▁▂▃▄▅▆▇█▇▆▅▄▃▂▁\x1b[0m\r\n",
        "\x1b[36m│\x1b[0m box drawing  \x1b[36m│\x1b[0m joins without \x1b[36m│\x1b[0m",
        "   \x1b[32m░░▒▒▓▓██\x1b[0m\r\n",
        "\x1b[36m├──────────────┼───────────────┤\x1b[0m   \x1b[35m▖▗▘▙▚▛▜▝▞▟\x1b[0m\r\n",
        "\x1b[36m│\x1b[0m at any size  \x1b[36m│\x1b[0m or scale      \x1b[36m│\x1b[0m",
        "   \x1b[34m⣿⣷⣯⣟⡿⢿⣻⣽⣾\x1b[0m\r\n",
        "\x1b[36m╰──────────────┴───────────────╯\x1b[0m\r\n\r\n",
        // Powerline segments in reverse video: the text takes the terminal's own background, so
        // it reads wherever the named colours do, on light and dark themes alike.
        "\x1b[34m\u{e0b6}\x1b[7m  main \x1b[0;34;42m\u{e0b0}",
        "\x1b[0;7;32m ✓ clean \x1b[0;32;43m\u{e0b0}\x1b[0;7;33m 3 ahead ",
        "\x1b[0;33m\u{e0b0}\x1b[0m  ",
        "\x1b[35m\u{e0b6}\x1b[7m rounded caps \x1b[27m\u{e0b4}\x1b[0m\r\n",
    ]
    .concat()
}

/// A fully saturated colour around the hue circle, from zero to one.
fn hue(t: f32) -> (u8, u8, u8) {
    let h = t * 6.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    let channel = |v: f32| (v * 255.0).round() as u8;
    (channel(r), channel(g), channel(b))
}

const CRATES: &[&str] = &[
    "proc-macro2",
    "unicode-ident",
    "quote",
    "syn",
    "serde",
    "smallvec",
    "bitflags",
    "log",
    "ropey",
    "tree-sitter",
    "flume",
    "parking_lot",
    "kurbo",
    "taffy",
    "swash",
    "wgpu-types",
    "naga",
    "wgpu-core",
    "wgpu",
    "zgui-reactive",
    "zgui-css",
    "zgui-view",
    "zgui-runtime",
    "zgui",
    "zgui-ui",
    "zgui-editor",
    "calc",
];

/// A build with Cargo's colours and a progress bar that redraws itself in place.
fn build(out: &dyn Fn(&str) -> bool) -> bool {
    let total = CRATES.len();
    for (index, name) in CRATES.iter().enumerate() {
        let filled = (index + 1) * 30 / total;
        let bar = format!(
            "\r\x1b[K\x1b[1;32m   Compiling\x1b[0m {name} v0.{}.{}\r\n\
             \x1b[1;36m    Building\x1b[0m [{}>{}] {}/{total}: {name}",
            index % 7,
            index * 3 % 10,
            "=".repeat(filled),
            " ".repeat(30 - filled),
            index + 1,
        );
        if !out(&bar) {
            return false;
        }
        thread::sleep(Duration::from_millis(70));
    }
    out(
        "\r\x1b[K\x1b[1;32m    Finished\x1b[0m `dev` profile [unoptimized + debuginfo] target(s) \
         in 1.94s\r\n",
    )
}

/// A test run: a few passes, one ignored test and the summary.
fn test(out: &dyn Fn(&str) -> bool) -> bool {
    let tests = [
        ("lexer::tests::numbers_and_operators", "ok"),
        ("lexer::tests::identifiers", "ok"),
        ("eval::tests::precedence", "ok"),
        ("eval::tests::right_associative_powers", "ok"),
        ("eval::tests::functions", "ignored"),
    ];
    if !out("\x1b[1;32m     Running\x1b[0m unittests src/main.rs\r\n\r\nrunning 5 tests\r\n") {
        return false;
    }
    for (name, result) in tests {
        thread::sleep(Duration::from_millis(120));
        let colour = if result == "ok" { 32 } else { 33 };
        if !out(&format!(
            "test {name} ... \x1b[{colour}m{result}\x1b[0m\r\n"
        )) {
            return false;
        }
    }
    out(
        "\r\ntest result: \x1b[32mok\x1b[0m. 4 passed; 0 failed; 1 ignored; \
         finished in 0.61s\r\n\r\n",
    )
}
