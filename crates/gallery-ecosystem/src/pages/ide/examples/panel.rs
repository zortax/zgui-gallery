//! The bottom panel: a terminal over a scripted shell, and a problems list.

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_terminal::{TerminalConfig, TerminalProps};
use zgui_ui::prelude::*;

use super::state::Ide;
use crate::pages::terminal::peer::{self, Script};

/// The scripted shell. Kept mounted while the Problems tab shows, so its history stays.
#[component]
fn PanelTerminal(ide: Ide) -> impl IntoView {
    let config = TerminalConfig {
        font_family: vec!["JetBrains Mono".to_owned(), "monospace".to_owned()],
        font_size: 12.5,
        padding: 8.0,
        ..TerminalConfig::default()
    };
    // gallery:hide-start
    let fonts = crate::mono::theme_mono_signal();
    let config = TerminalConfig {
        font_family: fonts.get_untracked(),
        ..config
    };
    let follow = zgui::reactive::RenderEffect::new(move |_| {
        let family = fonts.get();
        if let Some(terminal) = ide.terminal.get() {
            terminal.update_config(|config| config.font_family = family);
        }
    });
    on_cleanup_local(move || drop(follow));
    // gallery:hide-end
    view! {
        box(class = "ide-terminal") {
            Terminal(
                class = "ide-terminal__view",
                transport = peer::start(Script::Workspace),
                config = config,
                on_ready = Box::new(move |term| ide.terminal.set(Some(term))) as Box<dyn Fn(_)>
            )
        }
    }
}

/// One entry of the problems list.
#[component]
fn Problem(ide: Ide, path: &'static str, line: usize, message: &'static str) -> impl IntoView {
    view! {
        row(class = "ide-problem", on:click = move |_| ide.open_at(path, line)) {
            Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm, class = "ide-problem__icon")
            text(class = "ide-problem__message") {{message}}
            text(class = "ide-problem__where") {{format!("{path}:{line}")}}
        }
    }
}

/// The panel under the editor.
#[component]
pub fn BottomPanel(ide: Ide) -> impl IntoView {
    let tab = RwSignal::new_local("terminal".to_owned());
    view! {
        Tabs(value = tab, label = "Panel", class = "ide-panel") {
            row(class = "ide-panel__bar") {
                TabsList(variant = TabsListVariant::Line) {
                    TabsTrigger(value = "terminal") {"Terminal"}
                    TabsTrigger(value = "problems") {
                        "Problems"
                        Badge(variant = BadgeVariant::Secondary, class = "ide-panel__count") {"2"}
                    }
                }
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "ide-panel__action",
                    on:click = move |_| ide.run("cargo test")
                ) {
                    Lucide(icon = lucide::BUG, size = IconSize::Sm)
                    "Test"
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "ide-panel__action",
                    on:click = move |_| ide.run("cargo build")
                ) {
                    Lucide(icon = lucide::PLAY, size = IconSize::Sm)
                    "Build"
                }
            }
            TabsContent(value = "terminal", keep_mounted = true, class = "ide-panel__content") {
                PanelTerminal(ide = ide)
            }
            TabsContent(value = "problems", class = "ide-panel__content") {
                column(class = "ide-problems") {
                    Problem(
                        ide = ide,
                        path = "src/eval.rs",
                        line = 26,
                        message = "unreachable pattern: every operator is matched above"
                    )
                    Problem(
                        ide = ide,
                        path = "src/lexer.rs",
                        line = 42,
                        message = "this `map_err` can be written as `?` with `From`"
                    )
                }
            }
        }
    }
}
