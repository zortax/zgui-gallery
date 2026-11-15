//! What the shell prints that is more than a line: its help and its system summary.

use super::data::{HOST, LOGIN, OS_NAME, OS_VERSION};

pub const HELP: &str = "\x1b[1mCommands\x1b[0m\r\n\
    \x20 \x1b[36mls\x1b[0m [dir]   \x1b[36mcd\x1b[0m dir   \x1b[36mpwd\x1b[0m   \
    \x1b[36mcat\x1b[0m file   \x1b[36mecho\x1b[0m text\r\n\
    \x20 \x1b[36muname\x1b[0m [-a]   \x1b[36mwhoami\x1b[0m   \x1b[36mdate\x1b[0m   \
    \x1b[36mneofetch\x1b[0m   \x1b[36mclear\x1b[0m\r\n\
    \x1b[2mCtrl+C cancels the line, Ctrl+L clears the screen.\x1b[0m\r\n";

/// The system summary, beside a logo in the terminal's own colours.
pub fn neofetch() -> String {
    let logo = [
        "              ",
        "\x1b[1;35m  ██████████ \x1b[0m",
        "\x1b[1;35m        ███  \x1b[0m",
        "\x1b[1;35m      ███    \x1b[0m",
        "\x1b[1;34m    ███      \x1b[0m",
        "\x1b[1;34m  ███        \x1b[0m",
        "\x1b[1;34m  ██████████ \x1b[0m",
        "              ",
        "              ",
    ];
    let info = [
        format!("\x1b[1;35m{LOGIN}\x1b[0m@\x1b[1;35m{HOST}\x1b[0m"),
        "\x1b[2m---------\x1b[0m".to_owned(),
        format!("\x1b[1;34mOS\x1b[0m: {OS_NAME} {OS_VERSION} x86_64"),
        "\x1b[1;34mKernel\x1b[0m: 6.17.2-zgui".to_owned(),
        "\x1b[1;34mShell\x1b[0m: zsh 5.9".to_owned(),
        "\x1b[1;34mDE\x1b[0m: zgui Shell".to_owned(),
        "\x1b[1;34mCPU\x1b[0m: AMD Ryzen 7 7840U (16)".to_owned(),
        "\x1b[1;34mMemory\x1b[0m: 9.2 GiB / 32.0 GiB".to_owned(),
        swatches(),
    ];
    let mut text = String::from("\r\n");
    for (art, line) in logo.iter().zip(info.iter()) {
        text.push_str(art);
        text.push(' ');
        text.push_str(line);
        text.push_str("\r\n");
    }
    text.push_str("\r\n");
    text
}

/// The eight named colours as a row of blocks.
fn swatches() -> String {
    let mut row = String::new();
    for index in 0..8 {
        row.push_str(&format!("\x1b[4{index}m   "));
    }
    row.push_str("\x1b[0m");
    row
}
