use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::follow::keep_row_in_view;
use super::pane_head::PaneHeadProps;
use super::session::Session;
use super::watch::WatchItem;
use super::watch_row::{WATCH_ROW, WatchRowProps};

/// Up and Down select, Enter or F2 edits, Delete removes.
fn key(session: Session, key: &Key) -> bool {
    let watch = session.watch;
    if watch.editing.get_untracked().is_some() {
        return false;
    }
    let ids: Vec<u32> = watch
        .items
        .with_untracked(|i| i.iter().map(|i| i.id).collect());
    let at = watch
        .selected
        .get_untracked()
        .and_then(|s| ids.iter().position(|id| *id == s));
    let pick = |i: usize| watch.selected.set(ids.get(i).copied());
    match (key, at) {
        (Key::Named(NamedKey::ArrowDown), None) => pick(0),
        (Key::Named(NamedKey::ArrowDown), Some(i)) => {
            pick((i + 1).min(ids.len().saturating_sub(1)))
        }
        (Key::Named(NamedKey::ArrowUp), Some(i)) => pick(i.saturating_sub(1)),
        (Key::Named(NamedKey::Enter | NamedKey::F2), Some(i)) => watch.edit(ids[i]),
        (Key::Named(NamedKey::Delete | NamedKey::Backspace), Some(i)) => {
            watch.remove(ids[i]);
            // The next expression takes the selection, or the one before when it was the last.
            let next = ids.get(i + 1).or_else(|| ids.get(i.checked_sub(1)?));
            watch.selected.set(next.copied());
        }
        _ => return false,
    }
    true
}

/// The Watch section: expressions evaluated in the selected frame at every pause, each with
/// its value or, in the same place, its error.
///
/// Rows are keyed and placed at `index × height`, so removing one slides the rest up and a new
/// one opens for typing at the end, where nothing moves.
#[component]
pub fn WatchList(session: Session) -> impl IntoView {
    let watch = session.watch;
    let empty = Signal::derive_local(move || watch.items.with(Vec::is_empty));
    let height = move || {
        Some(format!(
            "{}px",
            watch.items.with(Vec::len) as f32 * WATCH_ROW
        ))
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());
    // The selected expression, a new one at the end too, is scrolled into view.
    let follow = RenderEffect::new(move |_| {
        let Some(id) = watch.selected.get() else {
            return;
        };
        if let Some(at) = watch
            .items
            .with_untracked(|i| i.iter().position(|i| i.id == id))
        {
            keep_row_in_view(watch.port, at, WATCH_ROW);
        }
    });
    on_cleanup_local(move || drop(follow));

    view! {
        column(class = "dbg-pane dbg-watch") {
            PaneHead(title = "Watch") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "dbg-watch__add",
                    a11y:label = "Add expression",
                    on:click = move |_| watch.add()
                ) {
                    Lucide(icon = lucide::PLUS)
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "dbg-watch__clear",
                    disabled = empty,
                    a11y:label = "Remove all expressions",
                    on:click = move |_| watch.remove_all()
                ) {
                    Lucide(icon = lucide::LIST_X)
                }
            }
            box(class = "dbg-pane__body") {
                box(node_ref = watch.port, class = "dbg-pane__port", on:double_click = move |_| watch.add()) {
                    box(
                        class = "dbg-list dbg-watch__list",
                        tabindex = Focus::Sequential,
                        style:height = height,
                        a11y:role = {Role::List},
                        a11y:label = "Watch expressions",
                        on:key_down = move |ev| {
                            if key(session, &ev.key) {
                                ev.prevent_default();
                                ev.stop_propagation();
                            }
                        }
                    ) {
                        for item in move || watch.items.get(), key = |item: &WatchItem| item.id {
                            WatchRow(session = session, id = item.id)
                        }
                    }
                }
                box(class = "dbg-face dbg-pane__empty", attr:data-on = move || on(empty.get())) {
                    Lucide(icon = lucide::EYE)
                    text {"Double-click or press + to watch an expression."}
                }
            }
        }
    }
}
