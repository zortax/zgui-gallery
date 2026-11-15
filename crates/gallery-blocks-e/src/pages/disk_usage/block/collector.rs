use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::collected_row::{CollectedRowProps, SLOT};
use super::format;
use super::tree::Id;
use super::usage::Usage;

/// The bin entries are dragged into before they are deleted together. It has a fixed size:
/// the list inside scrolls, the empty hint shares its cell, and the buttons are disabled
/// rather than removed while it is empty.
#[component]
pub fn Collector(usage: Usage) -> impl IntoView {
    let empty = Signal::derive_local(move || usage.collected.with(Vec::is_empty));
    let count = move || usage.collected.with(Vec::len);
    let delete_label = move || match count() {
        0 => "Delete items".to_owned(),
        1 => "Delete 1 item".to_owned(),
        n => format!("Delete {n} items"),
    };
    let ids = Memo::new(move |_| {
        let mut ids = usage.collected.get();
        ids.sort_unstable();
        ids
    });
    let state = move || {
        let drag = usage.drag.get();
        Some(match drag {
            Some(d) if d.over => "over".to_owned(),
            Some(_) => "armed".to_owned(),
            None => "idle".to_owned(),
        })
    };

    view! {
        column(
            class = "dusage-bin",
            node_ref = usage.bin,
            attr:data-state = state,
            a11y:role = {Role::Region},
            a11y:label = "Collector"
        ) {
            row(class = "dusage-bin__head") {
                box(class = "dusage-bin__icon") { Lucide(icon = lucide::TRASH_2, size = IconSize::Sm) }
                text(class = "dusage-bin__title") {"Collector"}
                spacer()
                text(class = "dusage-bin__count") {{move || format::items(count())}}
            }
            box(class = "dusage-bin__well") {
                column(class = "dusage-bin__hint", attr:data-shown = move || empty.get().then(|| "true".to_owned())) {
                    Lucide(icon = lucide::INBOX)
                    text {"Drag files or folders here to clean them up together"}
                }
                box(class = "dusage-bin__list") {
                    box(class = "dusage-bin__rows", style:height = move || Some(format!("{}px", count() as f64 * SLOT))) {
                        for id in move || ids.get(), key = |id: &Id| *id {
                            CollectedRow(usage = usage, id = id)
                        }
                    }
                }
            }
            row(class = "dusage-bin__total") {
                text(class = "dusage-bin__key") {"Reclaimable"}
                text(class = "dusage-bin__bytes") {{move || format::bytes(usage.reclaimable())}}
            }
            row(class = "dusage-bin__actions") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    disabled = empty,
                    class = "dusage-bin__clear",
                    on:click = move |_| usage.clear_collector()
                ) {
                    "Clear"
                }
                Button(
                    variant = ButtonVariant::Destructive,
                    size = ButtonSize::Sm,
                    disabled = empty,
                    class = "dusage-bin__delete",
                    on:click = move |_| usage.ask_delete()
                ) {
                    Lucide(icon = lucide::TRASH_2)
                    text {{move || delete_label()}}
                }
            }
        }
    }
}
