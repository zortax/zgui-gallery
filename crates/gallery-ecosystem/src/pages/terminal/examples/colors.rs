use zgui::prelude::*;
use zgui::{component, view};
use zgui_terminal::{TerminalConfig, TerminalProps};
use zgui_ui::prelude::*;

use super::peer::{self, Script};

const CSS: &str = include_str!("colors.css");

#[component]
pub fn TerminalColors() -> impl IntoView {
    install_stylesheet("example-terminal-colors", CSS);
    let palette = RwSignal::new_local(vec!["theme".to_owned()]);
    let selected = move || palette.get().first().cloned();
    // Pressing the chosen item would empty a single-choice group; keep one chosen.
    let choice = Binding::controlled(palette, move |picked: Vec<String>| {
        if !picked.is_empty() {
            palette.set(picked);
        }
    });
    let config = TerminalConfig {
        font_family: vec!["JetBrains Mono".to_owned(), "monospace".to_owned()],
        font_size: 12.0,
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
        column(class = "term-colors") {
            row(class = "term-colors__bar") {
                ToggleGroup(value = choice, size = ToggleSize::Sm, label = "Palette") {
                    ToggleGroupItem(value = "theme") {"Theme"}
                    ToggleGroupItem(value = "tinted") {"Tinted"}
                    ToggleGroupItem(value = "mono") {"Monochrome"}
                    ToggleGroupItem(value = "paper") {"Paper"}
                }
            }
            box(class = "term-colors__frame", attr:data-palette = selected) {
                Terminal(
                    class = "term-colors__terminal",
                    transport = peer::start(Script::Palette),
                    config = config
                )
            }
        }
    }
}
