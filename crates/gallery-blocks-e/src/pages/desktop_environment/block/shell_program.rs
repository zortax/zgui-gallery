//! A small shell behind the terminal window: no process and no pty, only a thread at the other
//! end of two channels. It edits a line, runs a handful of commands over the home folder in
//! `places.rs`, and names its directory in the window's title as a real shell does.

use std::thread;

use zgui_terminal::flume::{self, Receiver, Sender};
use zgui_terminal::transport::Channels;

use super::data::{HOST, LOGIN, OS_NAME, OS_VERSION};
use super::places::{Kind, Place, contents};
use super::shell_output::{HELP, neofetch};

/// Starts the shell on its own thread and answers with the transport that reaches it. The
/// thread ends when the terminal goes away: its channel closes and the next send fails.
pub fn start() -> Channels {
    let (to_shell, from_terminal) = flume::unbounded::<Vec<u8>>();
    let (to_terminal, from_shell) = flume::unbounded::<Vec<u8>>();
    thread::spawn(move || run(&from_terminal, &to_terminal));
    Channels::new(to_shell, from_shell)
}

struct Shell<'a> {
    output: &'a Sender<Vec<u8>>,
    cwd: Place,
}

impl Shell<'_> {
    /// Writes to the terminal. False once the terminal has gone.
    fn out(&self, text: &str) -> bool {
        self.output.send(text.as_bytes().to_vec()).is_ok()
    }

    fn prompt(&self) -> bool {
        self.out(&format!(
            "\x1b[1;32m{LOGIN}@{HOST}\x1b[0m:\x1b[1;34m{}\x1b[0m$ ",
            self.cwd.path()
        ))
    }

    /// OSC 0 sets the title, which the terminal reports to the window.
    fn title(&self) -> bool {
        self.out(&format!("\x1b]0;{LOGIN}@{HOST}: {}\x07", self.cwd.path()))
    }
}

fn run(input: &Receiver<Vec<u8>>, output: &Sender<Vec<u8>>) {
    let mut shell = Shell {
        output,
        cwd: Place::Home,
    };
    let greeting = format!(
        "\x1b[2m{OS_NAME} {OS_VERSION} · type \x1b[0;36mhelp\x1b[2m for the commands\x1b[0m\r\n"
    );
    // A login shell that greets with the machine's summary, as a `.zshrc` often does.
    if !shell.title()
        || !shell.out(&greeting)
        || !shell.prompt()
        || !shell.out("neofetch\r\n")
        || !shell.out(&neofetch())
        || !shell.prompt()
    {
        return;
    }

    let mut line: Vec<u8> = Vec::new();
    let mut escape = Escape::None;
    for bytes in input.iter() {
        for byte in bytes {
            // Arrow keys arrive as escape sequences; this shell has no history to walk.
            let inside = escape != Escape::None;
            escape = escape.step(byte);
            if inside || escape != Escape::None {
                continue;
            }
            let ok = match byte {
                b'\r' => {
                    let command = String::from_utf8_lossy(&line).trim().to_owned();
                    line.clear();
                    shell.out("\r\n") && execute(&mut shell, &command) && shell.prompt()
                }
                // Backspace removes one whole character, however many bytes it took.
                0x7f | 0x08 => {
                    if line.is_empty() {
                        true
                    } else {
                        while line.pop().is_some_and(|b| b & 0xc0 == 0x80) {}
                        shell.out("\x08 \x08")
                    }
                }
                0x03 => {
                    line.clear();
                    shell.out("^C\r\n") && shell.prompt()
                }
                0x0c => {
                    let typed = String::from_utf8_lossy(&line).into_owned();
                    shell.out("\x1b[2J\x1b[H") && shell.prompt() && shell.out(&typed)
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
fn execute(shell: &mut Shell<'_>, command: &str) -> bool {
    let (name, rest) = command.split_once(' ').unwrap_or((command, ""));
    let rest = rest.trim();
    match name {
        "" => true,
        "help" => shell.out(HELP),
        "ls" => list(shell, rest),
        "cd" => change_dir(shell, rest),
        "pwd" => shell.out(&format!("/home/{LOGIN}{}\r\n", &shell.cwd.path()[1..])),
        "cat" => cat(shell, rest),
        "echo" => shell.out(rest) && shell.out("\r\n"),
        "uname" => uname(shell, rest),
        "whoami" => shell.out(&format!("{LOGIN}\r\n")),
        "hostname" => shell.out(&format!("{HOST}\r\n")),
        "date" => shell.out("Sat Oct 17 14:32:05 CEST 2026\r\n"),
        "neofetch" | "fastfetch" => shell.out(&neofetch()),
        "clear" => shell.out("\x1b[2J\x1b[H"),
        "exit" => shell.out("\x1b[2mClose the window to end the session.\x1b[0m\r\n"),
        _ => shell.out(&format!(
            "\x1b[31m{name}: command not found\x1b[0m  \x1b[2m(try \x1b[0mhelp\x1b[2m)\x1b[0m\r\n"
        )),
    }
}

fn list(shell: &Shell<'_>, path: &str) -> bool {
    let place = if path.is_empty() {
        Some(shell.cwd)
    } else {
        Place::at(path)
    };
    let Some(place) = place else {
        return shell.out(&format!(
            "ls: cannot access '{path}': No such file or directory\r\n"
        ));
    };
    let names: Vec<String> = place
        .entries()
        .iter()
        .map(|entry| match entry.kind {
            Kind::Folder => format!("\x1b[1;34m{}\x1b[0m", entry.name),
            Kind::Archive | Kind::Disk => format!("\x1b[1;31m{}\x1b[0m", entry.name),
            Kind::Image => format!("\x1b[35m{}\x1b[0m", entry.name),
            _ => entry.name.to_owned(),
        })
        .collect();
    shell.out(&names.join("  ")) && shell.out("\r\n")
}

fn change_dir(shell: &mut Shell<'_>, path: &str) -> bool {
    let target = match path {
        "" | "~" => Some(Place::Home),
        ".." => Some(shell.cwd.parent().unwrap_or(Place::Home)),
        _ => Place::at(path).or_else(|| {
            shell
                .cwd
                .entries()
                .iter()
                .find(|entry| entry.name == path.trim_end_matches('/'))
                .and_then(|entry| entry.opens)
        }),
    };
    match target {
        Some(place) => {
            shell.cwd = place;
            shell.title()
        }
        None => shell.out(&format!("cd: no such file or directory: {path}\r\n")),
    }
}

fn cat(shell: &Shell<'_>, path: &str) -> bool {
    if path.is_empty() {
        return shell.out("cat: give it a file, such as \x1b[1mnotes.md\x1b[0m\r\n");
    }
    match contents(path) {
        Some(text) => shell.out(&text.replace('\n', "\r\n")),
        None => shell.out(&format!("cat: {path}: No such file or directory\r\n")),
    }
}

fn uname(shell: &Shell<'_>, flags: &str) -> bool {
    match flags {
        "-a" => shell.out(&format!(
            "Linux {HOST} 6.17.2-zgui #1 SMP PREEMPT_DYNAMIC x86_64 GNU/Linux\r\n"
        )),
        "-r" => shell.out("6.17.2-zgui\r\n"),
        _ => shell.out("Linux\r\n"),
    }
}
