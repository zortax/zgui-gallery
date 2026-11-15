use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::console::Console;
use super::level_chip::LevelChipProps;
use super::line::Line;
use super::message::MessageProps;

/// The slot for the row at `index`, which shows whichever line is at that position now.
///
/// The position is narrowed to a line id with a memo. A memo wakes its readers only when its
/// own answer changes, so when lines are appended this row's memo runs, finds the same line,
/// and nothing is rebuilt; only a filter change, which moves every line, rebuilds the row.
#[component]
pub fn LogRow(console: Console, index: usize) -> impl IntoView {
    let id = Memo::new(move |_| console.visible.with(|v| v.get(index).copied()));

    view! {
        box(class = "logcon-slot") {{
            move || id.get().and_then(|id| console.line(id).map(|line| {
                view! { LogLine(console = console, id = id, line = line) }.into_view()
            }))
        }}
    }
}

/// One line: its time, its level, its source and its message.
///
/// A row is not focusable. A press would move the focus onto it, and a row scrolled out of the
/// window is destroyed with the focus inside it; the list holds the focus instead, and the row
/// showing the selected line tells the list that it is the one to name.
#[component]
fn LogLine(console: Console, id: u32, line: Line) -> impl IntoView {
    let selected = move || console.selected.get() == Some(id);
    // The match Enter moved to is the selected line while the search has a current match.
    let current = move || selected() && console.found.get().is_some();
    let node = NodeRef::new();
    let named = RenderEffect::new(move |_| console.mark_row(node, selected()));
    on_cleanup_local(move || {
        drop(named);
        console.mark_row(node, false);
    });

    view! {
        row(
            node_ref = node,
            class = "logcon-row",
            attr:data-level = line.level.key(),
            attr:data-selected = move || selected().then(|| "true".to_owned()),
            attr:data-current = move || current().then(|| "true".to_owned()),
            a11y:role = {Role::Row},
            a11y:selected = move || selected(),
            on:pointer_down = move |ev| {
                // A secondary press selects too, so the context menu acts on what it points at.
                if ev.primary || ev.button == Some(PointerButton::Secondary) {
                    console.pick(id);
                }
            }
        ) {
            text(class = "logcon-row__time") {{line.clock()}}
            LevelChip(level = line.level)
            text(class = "logcon-row__source") {{line.source().name}}
            Message(console = console, text = line.message)
        }
    }
}
