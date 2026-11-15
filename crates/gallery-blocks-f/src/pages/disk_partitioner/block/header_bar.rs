use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::DEVICES;
use super::format;
use super::partitioner::Partitioner;

/// The window's title, the session it runs in, and Apply, which stays in place and is disabled
/// while nothing is queued. Its count has a slot of fixed width.
#[component]
pub fn HeaderBar(parts: Partitioner) -> impl IntoView {
    let count = move || parts.ops.with(Vec::len);
    let idle = Signal::derive_local(move || count() == 0);
    let total: u64 = DEVICES.iter().map(|d| d.bytes).sum();
    let session = format!(
        "Live session · {} disks · {} in all",
        DEVICES.len(),
        format::sold(total)
    );

    view! {
        row(class = "dpart-head") {
            box(class = "dpart-head__icon") {
                Lucide(icon = lucide::HARD_DRIVE, size = IconSize::Md)
            }
            column(class = "dpart-head__titles") {
                text(class = "dpart-head__name") {"Partition Editor"}
                text(class = "dpart-head__session") {{session}}
            }
            spacer()
            Button(
                size = ButtonSize::Sm,
                class = "dpart-head__apply",
                disabled = idle,
                attr:data-count = move || Some(count().to_string()),
                on:click = move |_| parts.drafts.confirm_open.set(true)
            ) {
                Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                "Apply"
                box(class = "dpart-head__count") {{move || count().to_string()}}
            }
        }
    }
}
