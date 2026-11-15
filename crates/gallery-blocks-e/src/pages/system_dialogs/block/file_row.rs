use zgui::prelude::*;
use zgui::{component, view};

use super::dialogs::Dialogs;
use super::file_icon::FileIconProps;
use super::files::ENTRIES;
use super::format::{items, modified, size};
use super::fs::item_count;

/// Every row's height, in CSS pixels, as `block.css` sets it. Rows are placed at multiples
/// of it, which is what lets them slide.
pub const ROW_HEIGHT: f32 = 32.0;

/// One file or folder. Its place is a `translateY` that transitions, so a new sort slides it;
/// when the filter hides it, it fades where it was.
///
/// The row is not a tab stop of its own: the list is. A press selects it, a double press
/// opens it.
#[component]
pub fn FileRow(
    dialogs: Dialogs,
    entry: usize,
    order: Memo<Vec<usize>>,
    node: NodeRef,
) -> impl IntoView {
    let chooser = dialogs.chooser;
    let file = ENTRIES[entry];
    let slot = move || order.with(|order| order.iter().position(|&i| i == entry));
    // A hidden row keeps its last place, so it fades out where it was rather than flying off.
    let last = StoredValue::new(0usize);
    let place = move || {
        if let Some(found) = slot() {
            last.set_value(found);
        }
        last.get_value()
    };
    let transform = move || Some(format!("translateY({}px)", place() as f32 * ROW_HEIGHT));
    let selected = move || chooser.selected.get() == Some(entry);
    let size = match file.opens {
        Some(folder) => items(item_count(folder)),
        None => size(file.size),
    };

    view! {
        box(
            class = "sd-row-slot",
            style:transform = transform,
            attr:data-hidden = move || slot().is_none().then(|| "true".to_owned()),
            a11y:hidden = move || slot().is_none()
        ) {
            control(
                class = "sd-row",
                node_ref = node,
                tabindex = Focus::Programmatic,
                attr:data-selected = move || selected().then(|| "true".to_owned()),
                a11y:role = {Role::Row},
                a11y:label = file.name,
                a11y:selected = selected,
                on:click = move |_| {
                    chooser.select(entry);
                    chooser.list.focus();
                },
                on:double_click = move |_| dialogs.activate(entry)
            ) {
                row(class = "sd-row__name") {
                    FileIcon(kind = file.kind)
                    text(class = "sd-row__label") {{file.name}}
                }
                text(class = "sd-row__size") {{size}}
                text(class = "sd-row__modified") {{modified(file.modified)}}
            }
        }
    }
}
