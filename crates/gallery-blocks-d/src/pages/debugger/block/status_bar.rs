use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::call_stack::state_key;
use super::session::Session;

/// What the status bar says the program is doing; one shows at a time, in one stacked cell.
const WORDS: [(&str, &str); 6] = [
    ("running", "Running"),
    ("breakpoint", "Paused on breakpoint"),
    ("step", "Paused"),
    ("pause", "Paused"),
    ("exception", "Paused on exception"),
    ("ended", "Not running"),
];

/// The status bar. Its colour is the debugger's while a session is live, which only its
/// background says, with a transition.
///
/// The items on the left share one wrapping line of fixed height that clips, so where the bar
/// is narrow the last ones go whole rather than cut; the frame's place sits apart on the right
/// in a slot sized for the longest.
#[component]
pub fn StatusBar(session: Session) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let state = move || state_key(session.phase.get());
    let place = move || {
        session
            .selected_frame()
            .filter(|_| session.paused())
            .map(|f| f.place())
            .unwrap_or_default()
    };
    let bps = move || {
        let (on, all) = session
            .breakpoints
            .list
            .with(|l| (l.iter().filter(|b| b.enabled).count(), l.len()));
        format!("{on}/{all}")
    };

    view! {
        row(class = "dbg-status", attr:data-live = move || on(session.live()), a11y:role = {Role::Status}) {
            row(class = "dbg-status__items") {
                row(class = "dbg-status__item dbg-status__state") {
                    Lucide(icon = lucide::BUG, size = IconSize::Sm)
                    stack(class = "dbg-status__words") {
                        {WORDS.iter().map(|(key, words)| view! {
                            text(class = "dbg-face", attr:data-on = move || on(state() == *key)) {{*words}}
                        }.into_view()).collect::<Vec<_>>()}
                    }
                }
                row(class = "dbg-status__item") {
                    Lucide(icon = lucide::FILE_COG, size = IconSize::Sm)
                    text {"Debug calc"}
                }
                row(class = "dbg-status__item") {
                    Lucide(icon = lucide::CIRCLE_DOT, size = IconSize::Sm)
                    text {"Breakpoints"}
                    text(class = "dbg-status__count") {{move || bps()}}
                }
                text(class = "dbg-status__item") {"lldb-dap 19.1"}
                text(class = "dbg-status__item") {"Rust 1.90"}
            }
            text(class = "dbg-status__place") {{move || place()}}
        }
    }
}
