use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::chord_chips::ChordChipsProps;
use super::highlighted::HighlightedProps;
use super::keymap::{Keymap, ROW_H};
use super::model::{Notice, Source};
use super::recorder::RecorderProps;

/// One keybinding: the command's name and identifier, its keycaps, the context it applies in
/// and where it comes from. Every cell is a single line of fixed height: the keycaps and the recorder
/// share the keybinding cell, and the Default and User badges share the source cell, so editing
/// a row changes what it shows and never its size.
#[component]
pub fn TableRow(keymap: Keymap, id: u32) -> impl IntoView {
    // The row's own copy: it changes only when this row does, not when another one is edited.
    let row = Memo::new(move |_| keymap.row(id));
    let first = row
        .get_untracked()
        .expect("the table lists only rows that exist");
    let command = Keymap::command(&first);
    let flag = |on: bool| on.then(|| "true".to_owned());
    let node = NodeRef::new();
    let active = move || keymap.cursor.get() == Some(id);
    keymap.active_row.track(node, active);
    let editing = move || keymap.editing.get() == Some(id);
    let user = move || row.with(|r| r.as_ref().is_some_and(|r| r.source == Source::User));
    let clashing = move || {
        keymap.notice.with(|n| match n {
            Notice::Conflict { row, others, .. } => *row == id || others.contains(&id),
            _ => false,
        })
    };
    let hits = Signal::derive_local(move || {
        keymap
            .listing
            .with(|l| l.hits.get(&id).cloned().unwrap_or_default())
    });
    let place = move || {
        keymap
            .position(id)
            .map(|at| format!("translateY({}px)", at as f32 * ROW_H))
    };
    let when = move || row.with(|r| r.as_ref().map_or("", |r| r.when));
    let label = move || {
        row.with(|r| {
            let keys = r
                .as_ref()
                .and_then(|r| r.chord)
                .map_or_else(|| "no keybinding".to_owned(), |c| c.text());
            format!("{}, {keys}", command.title)
        })
    };

    view! {
        box(
            node_ref = node,
            class = "keymap-row",
            style:transform = place,
            tabindex = Focus::Programmatic,
            a11y:role = {Role::Row},
            a11y:label = label,
            a11y:description = {command.category.name()},
            a11y:selected = active,
            attr:data-active = move || flag(active()),
            attr:data-focused = move || flag(active() && keymap.table_focused.get()),
            attr:data-editing = move || flag(editing()),
            attr:data-clash = move || flag(clashing()),
            // The table keeps the focus and names the active row; a press only moves the row.
            on:pointer_down = move |ev| {
                if matches!(ev.button, Some(PointerButton::Primary | PointerButton::Secondary)) {
                    ev.prevent_default();
                    keymap.cursor.set(Some(id));
                    keymap.port.focus();
                }
            },
            on:double_click = move |_| keymap.begin_edit(id)
        ) {
            row(class = "keymap-cell keymap-cell--command") {
                box(class = "keymap-dot", attr:data-cat = {Some(command.category.slug().to_owned())})
                row(class = "keymap-command") {
                    Highlighted(text = command.title, hits = hits, class = "keymap-command__title")
                    box(class = "keymap-command__id") {{command.id}}
                }
            }
            stack(class = "keymap-cell keymap-cell--keys") {
                box(class = "keymap-keys", attr:data-hidden = move || flag(editing())) {
                    {{move || match row.with(|r| r.as_ref().and_then(|r| r.chord)) {
                        Some(chord) => AnyView::new(view! { ChordChips(chord = chord) }),
                        None => AnyView::new(view! { text(class = "keymap-none") {"—"} }),
                    }}}
                }
                if move || editing() {
                    Recorder(keymap = keymap)
                } else {}
            }
            box(class = "keymap-cell keymap-cell--when", attr:data-empty = move || flag(when().is_empty())) {
                {move || match when() { "" => "—", when => when }}
            }
            row(class = "keymap-cell keymap-cell--source") {
                stack(class = "keymap-source") {
                    Badge(variant = BadgeVariant::Outline, attr:data-shown = move || flag(!user())) {"Default"}
                    Badge(variant = BadgeVariant::Default, attr:data-shown = move || flag(user())) {"User"}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "keymap-reset",
                    attr:tabindex = Focus::Programmatic.as_str(),
                    a11y:label = "Reset keybinding",
                    attr:data-shown = move || flag(user()),
                    on:pointer_down = move |ev| ev.stop_propagation(),
                    on:click = move |_| keymap.reset(id)
                ) {
                    Lucide(icon = lucide::ROTATE_CCW, size = IconSize::Sm)
                }
            }
        }
    }
}
