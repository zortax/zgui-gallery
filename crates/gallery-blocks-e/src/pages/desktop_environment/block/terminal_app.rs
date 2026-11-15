use zgui::prelude::*;
use zgui::{component, view};
use zgui_terminal::{TerminalConfig, TerminalHandle, TerminalProps};

use super::apps::App;
use super::desktop::Desktop;
use super::shell_program;

/// The terminal: zgui-terminal in front of the small shell of `shell_program.rs`. The shell
/// names its directory with an escape sequence, and the terminal hands that to the window as
/// its title. The terminal takes the keyboard whenever its window comes forward.
#[component]
pub fn TerminalApp(desktop: Desktop) -> impl IntoView {
    let window = desktop.window(App::Terminal);
    let handle = RwSignal::new_local(None::<TerminalHandle>);
    window.take_keyboard(move || {
        if let Some(terminal) = handle.get_untracked() {
            terminal.focus();
        }
    });
    let config = TerminalConfig {
        font_family: vec!["JetBrains Mono".to_owned(), "monospace".to_owned()],
        font_size: 12.5,
        padding: 8.0,
        ..TerminalConfig::default()
    };
    // gallery:hide-start
    let mono = gallery_kit::theme::use_theme_state()
        .theme
        .get_untracked()
        .mono_font;
    let config = TerminalConfig {
        font_family: vec![
            mono.to_owned(),
            "JetBrains Mono".to_owned(),
            "monospace".to_owned(),
        ],
        ..config
    };
    // gallery:hide-end

    view! {
        box(class = "de-term") {
            Terminal(
                class = "de-term__view",
                transport = shell_program::start(),
                config = config,
                on_ready = Box::new(move |terminal| handle.set(Some(terminal))) as Box<dyn Fn(_)>,
                on_title = Box::new(move |title: Option<String>| {
                    window.title.set(title.unwrap_or_else(|| App::Terminal.title().to_owned()));
                }) as Box<dyn Fn(_)>
            )
        }
    }
}
