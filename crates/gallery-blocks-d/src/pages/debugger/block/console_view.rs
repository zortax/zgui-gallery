use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Line;
use super::session::Session;

/// The debug console: the program's output and the debugger's messages, then a prompt that
/// evaluates an expression in the selected frame. Up and Down at the prompt walk its history.
#[component]
pub fn ConsoleView(session: Session) -> impl IntoView {
    let console = session.console;

    view! {
        column(class = "dbg-console") {
            box(node_ref = console.port, class = "dbg-console__port", a11y:role = {Role::Log}, a11y:label = "Debug console") {
                for line in move || console.lines.get(), key = |l: &Line| l.id {
                    box(class = "dbg-console__line", attr:data-kind = {Some(line.kind.name().to_owned())}) {
                        text {{line.text.to_string()}}
                    }
                }
            }
            InputGroup(class = "dbg-prompt") {
                InputGroupAddon { text(class = "dbg-prompt__mark") {"›"} }
                InputGroupInput(
                    value = console.draft,
                    node_ref = console.input,
                    placeholder = "Evaluate an expression in the selected frame",
                    class = "dbg-prompt__input",
                    a11y:label = "Evaluate expression",
                    on:key_down = move |ev| match &ev.key {
                        Key::Named(NamedKey::Enter) => {
                            session.submit();
                            ev.prevent_default();
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            console.recall(true);
                            ev.prevent_default();
                        }
                        Key::Named(NamedKey::ArrowDown) => {
                            console.recall(false);
                            ev.prevent_default();
                        }
                        _ => {}
                    }
                )
            }
        }
    }
}
