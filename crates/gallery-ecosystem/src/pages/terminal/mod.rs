//! The zgui-terminal page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::colors::TerminalColorsProps;
use examples::echo::TerminalEchoProps;
use examples::playground::TerminalPlaygroundProps;

pub(crate) use examples::peer;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const TERMINAL_PROPS: &[PropDoc] = &[
    prop!(
        "transport",
        "impl Transport",
        "—",
        "Carries bytes to and from the program: Pty, Channels, ReadWrite or your own."
    ),
    prop!(
        "session",
        "TerminalSession",
        "—",
        "A running terminal that outlives the view. Use instead of transport."
    ),
    prop!(
        "config",
        "TerminalConfig",
        "default",
        "Fonts, spacing, scrollback, cursor and behaviour."
    ),
    prop!(
        "on_ready",
        "Box<dyn Fn(TerminalHandle)>",
        "—",
        "Called once with the handle that drives the terminal."
    ),
    prop!(
        "on_title",
        "Box<dyn Fn(Option<String>)>",
        "—",
        "Called when the program sets its title."
    ),
    prop!(
        "on_exit",
        "Box<dyn Fn(ExitStatus)>",
        "—",
        "Called when the program exits."
    ),
    prop!(
        "on_event",
        "Box<dyn Fn(TerminalEvent)>",
        "—",
        "Called for every terminal event."
    ),
    prop!(
        "on_key",
        "KeyFilter",
        "—",
        "Sees every key before it is encoded. Return true to keep it from the program."
    ),
    prop!(
        "input",
        "Signal<Input>",
        "Live",
        "Held blocks typing; selection and scrolling still work."
    ),
    prop!(
        "clipboard",
        "Rc<dyn Clipboard>",
        "desktop",
        "The clipboard used for copy and paste."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the terminal's own."
    ),
];

const CONFIG_PROPS: &[PropDoc] = &[
    prop!(
        "font_family",
        "Vec<String>",
        "[\"monospace\"]",
        "Font families, tried in order. The cell size is measured from them."
    ),
    prop!("font_size", "f32", "14.0", "In CSS pixels."),
    prop!(
        "line_height",
        "f32",
        "1.2",
        "A multiple of the font's line height."
    ),
    prop!("letter_spacing", "f32", "0.0", "Extra space between cells."),
    prop!(
        "padding",
        "f32",
        "6.0",
        "Space around the grid, inside the terminal."
    ),
    prop!(
        "colors",
        "ColorPalette",
        "Catppuccin",
        "Fallback palette for colours not set in CSS."
    ),
    prop!(
        "cursor",
        "CursorConfig",
        "block",
        "Shape, blinking and the unfocused style."
    ),
    prop!("scrollback", "usize", "10000", "Lines of history."),
    prop!(
        "builtin_glyphs",
        "bool",
        "true",
        "Draws box-drawing, block and powerline glyphs to fit the cell."
    ),
    prop!(
        "kitty_keyboard",
        "bool",
        "true",
        "Offers the kitty keyboard protocol."
    ),
    prop!(
        "copy_on_select",
        "bool",
        "true",
        "Copies a selection to the primary selection."
    ),
];

const HANDLE_PROPS: &[PropDoc] = &[
    prop!(
        "write(bytes)",
        "impl Into<Vec<u8>>",
        "—",
        "Sends bytes to the program, as if typed."
    ),
    prop!(
        "paste(text)",
        "impl Into<String>",
        "—",
        "Pastes text, using bracketed paste if the program enabled it."
    ),
    prop!(
        "update_config(|c| …)",
        "FnOnce(&mut TerminalConfig)",
        "—",
        "Changes fonts, spacing or behaviour."
    ),
    prop!(
        "search / search_step",
        "String, SearchOptions",
        "—",
        "Searches the history and steps between matches."
    ),
    prop!(
        "scroll(request)",
        "ScrollRequest",
        "—",
        "Scrolls the history."
    ),
    prop!(
        "select_all / copy",
        "ClipboardKind",
        "—",
        "Selects everything, or copies the selection."
    ),
    prop!(
        "clear / reset",
        "ClearMode",
        "—",
        "Clears the screen or the history, or resets the emulator."
    ),
    prop!(
        "title() / dimensions()",
        "Signal",
        "—",
        "The program's title and the grid size."
    ),
    prop!(
        "contents()",
        "Contents",
        "—",
        "The screen and history as text."
    ),
];

const COLOR_VARS: &[PropDoc] = &[
    prop!("color", "CSS", "—", "Text colour."),
    prop!(
        "--terminal-background",
        "color",
        "code background",
        "The background."
    ),
    prop!(
        "--terminal-foreground",
        "color",
        "foreground",
        "The default text colour."
    ),
    prop!(
        "--terminal-black … --terminal-white",
        "color",
        "from tokens",
        "The eight standard colours."
    ),
    prop!(
        "--terminal-bright-black … -bright-white",
        "color",
        "from tokens",
        "The eight bright colours."
    ),
    prop!(
        "--terminal-cursor / -cursor-text",
        "color",
        "primary",
        "The cursor and the character under it."
    ),
    prop!(
        "--terminal-selection / -selection-text",
        "color",
        "info 30%",
        "Selected cells."
    ),
    prop!(
        "--terminal-match / -match-current",
        "color",
        "—",
        "Search matches."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Ctrl+Shift+C"],
        action: "Copies the selection.",
    },
    KeyDoc {
        keys: &["Ctrl+Shift+V"],
        action: "Pastes.",
    },
    KeyDoc {
        keys: &["Double click", "Triple click"],
        action: "Selects a word or a line.",
    },
    KeyDoc {
        keys: &["Ctrl+drag"],
        action: "Selects a rectangle.",
    },
    KeyDoc {
        keys: &["Shift+drag", "Shift+Wheel"],
        action: "Selects and scrolls even when the program captures the mouse.",
    },
    KeyDoc {
        keys: &["Middle click"],
        action: "Pastes the primary selection on Linux.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "zgui-terminal",
            lead = "A terminal emulator component that runs over a pty or any other byte stream.",
            trail = vec!["Ecosystem"],
            crates = vec!["zgui-terminal", "alacritty_terminal", "portable-pty"]
        ) {
            Example(
                files = sources![
                    "examples/playground.rs",
                    "examples/shell.rs",
                    "examples/demo.rs",
                    "examples/terminal.css"
                ],
                height = "500px",
                padded = false,
                center = false
            ) {
                TerminalPlayground()
            }
            Callout(kind = CalloutKind::Note, title = "Shell tab") {
                Prose(text = "The Shell tab runs your `$SHELL` in your home directory. It is \
                              closed when you leave the tab.")
            }
            Section(title = "Installation") {
                Prose(text = "The `pty` feature adds the `Pty` transport and re-exports `portable_pty`.")
                CodeBlock(code = INSTALL, lang = Lang::Toml, title = "Cargo.toml")
            }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "The terminal sizes its grid to fit its box, so give it a definite size.")
            }
            Section(title = "Examples") {
                Example(
                    title = "Channels",
                    description = "A thread reads input from one channel and writes output to \
                                   the other. No process involved.",
                    files = sources!["examples/echo.rs", "examples/echo.css"],
                    height = "260px",
                    padded = false,
                    center = false
                ) {
                    TerminalEcho()
                }
                SubSection(title = "The scripted shell") {
                    Prose(text = "The Demo tab above uses the same approach, with a line editor, a few \
                                  commands and a fake cargo build.")
                    CodeBlock(
                        code = PEER,
                        lang = Lang::Rust,
                        title = "peer.rs",
                        line_numbers = true,
                        max_lines = 24_usize
                    )
                }
            }
            Section(title = "Theming") {
                Prose(text = "Colours are set in CSS: `color` for text, `--terminal-*` custom \
                              properties for the rest. Colours a program sets with OSC 4 take \
                              precedence.")
                Prose(text = "Fonts are set in `TerminalConfig` (`font_family`, `font_size`). Change \
                              them at runtime with `update_config`.")
                Example(
                    title = "Palettes from tokens",
                    description = "Palettes that map `--terminal-*` properties to zgui-ui tokens.",
                    files = sources!["examples/colors.rs", "examples/colors.css"],
                    height = "420px",
                    padded = false,
                    center = false
                ) {
                    TerminalColors()
                }
                PropsTable(props = COLOR_VARS, caption = "Properties the terminal reads")
            }
            Section(title = "API reference") {
                PropsTable(props = TERMINAL_PROPS, caption = "Terminal")
                PropsTable(props = CONFIG_PROPS, caption = "TerminalConfig")
                PropsTable(props = HANDLE_PROPS, caption = "TerminalHandle")
            }
            Section(title = "Keyboard and pointer") {
                Prose(text = "All other keys go to the program. An `on_key` filter can intercept them \
                              first.")
                KeyboardTable(keys = KEYS)
            }
        }
    }
}

const PEER: &str = include_str!("examples/peer.rs");

const INSTALL: &str = r#"[dependencies]
zgui = "0.1"
zgui-terminal = { git = "https://github.com/zortax/zgui-terminal", features = ["pty"] }"#;

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_terminal::portable_pty::CommandBuilder;
use zgui_terminal::transport::Pty;
use zgui_terminal::{TerminalConfig, TerminalProps};

#[component]
fn Shell() -> impl IntoView {
    let mut command = CommandBuilder::new("/bin/bash");
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    let transport = Pty::spawn(command).expect("a shell");
    let config = TerminalConfig {
        font_family: vec!["JetBrains Mono".into(), "monospace".into()],
        font_size: 13.0,
        ..TerminalConfig::default()
    };

    view! {
        box(class = "frame") {
            Terminal(class = "terminal", transport = transport, config = config)
        }
    }
}"#;
