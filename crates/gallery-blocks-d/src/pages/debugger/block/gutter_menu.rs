use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::session::{MenuTarget, Phase, Reason, Session};

/// The editor's context menu. In the gutter it adds, edits, disables and removes the line's
/// breakpoint; over the code it runs to the line and watches or evaluates the word pressed on.
#[component]
pub fn GutterMenu(session: Session) -> impl IntoView {
    let bps = session.breakpoints;
    let target = move || session.menu.get();
    let in_gutter = move || target().is_some_and(|t| t.gutter);
    let bp = move || target().and_then(|t| bps.at(t.file, t.line));
    let has_bp = move || bp().is_some();
    let act = move |f: fn(Session, MenuTarget)| {
        UnsyncCallback::new(move |()| {
            if let Some(t) = session.menu.get_untracked() {
                f(session, t);
            }
        })
    };
    let word = move || target().and_then(|t| t.word);
    let no_word = Signal::derive_local(move || word().is_none());
    let cannot_run = Signal::derive_local(
        move || !matches!(session.phase.get(), Phase::Paused(r) if r != Reason::Exception),
    );

    view! {
        if move || in_gutter() {
            if move || has_bp() {
                MenuItem(on_select = act(|s, t| s.breakpoints.toggle(t.file, t.line)), shortcut = "F9") {
                    Lucide(icon = lucide::CIRCLE_X)
                    "Remove Breakpoint"
                }
                MenuItem(on_select = act(|s, t| s.edit_condition(t.file, t.line))) {
                    Lucide(icon = lucide::PENCIL)
                    "Edit Condition…"
                }
                MenuItem(on_select = act(|s, t| {
                    if let Some(b) = s.breakpoints.at(t.file, t.line) {
                        s.breakpoints.set_enabled(b.id, !b.enabled);
                    }
                })) {
                    Lucide(icon = lucide::CIRCLE_OFF)
                    text {{move || if bp().is_some_and(|b| b.enabled) { "Disable Breakpoint" } else { "Enable Breakpoint" }}}
                }
            } else {
                MenuItem(on_select = act(|s, t| s.breakpoints.toggle(t.file, t.line)), shortcut = "F9") {
                    Lucide(icon = lucide::CIRCLE_DOT)
                    "Add Breakpoint"
                }
                MenuItem(on_select = act(|s, t| s.edit_condition(t.file, t.line))) {
                    Lucide(icon = lucide::DIAMOND)
                    "Add Conditional Breakpoint…"
                }
            }
        } else {
            MenuItem(on_select = act(|s, t| s.run_to(t.file, t.line)), disabled = cannot_run) {
                Lucide(icon = lucide::CORNER_DOWN_RIGHT)
                "Run to Line"
            }
            MenuItem(on_select = act(|s, t| s.breakpoints.toggle(t.file, t.line)), shortcut = "F9") {
                Lucide(icon = lucide::CIRCLE_DOT)
                "Toggle Breakpoint"
            }
            MenuSeparator()
            MenuItem(on_select = act(|s, t| {
                if let Some(word) = t.word {
                    s.watch.add_expr(&word);
                }
            }), disabled = no_word) {
                Lucide(icon = lucide::EYE)
                text {{move || word().map_or("Add to Watch".to_owned(), |w| format!("Add “{w}” to Watch"))}}
            }
            MenuItem(on_select = act(|s, t| {
                if let Some(word) = t.word {
                    s.console.draft.set(word);
                    s.submit();
                }
            }), disabled = no_word) {
                Lucide(icon = lucide::SQUARE_TERMINAL)
                "Evaluate in Debug Console"
            }
        }
    }
}
