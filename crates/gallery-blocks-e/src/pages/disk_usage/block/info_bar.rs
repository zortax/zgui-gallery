use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::format;
use super::usage::Usage;

/// What the pointer is over, in a bar of fixed height under the map: its path, its type, its
/// share of the folder shown and its size. With nothing hovered it describes the folder.
/// Every number has a slot of its own width, so moving across the map changes only text.
#[component]
pub fn InfoBar(usage: Usage) -> impl IntoView {
    let subject = move || usage.hovered.get().unwrap_or_else(|| usage.folder.get());
    let tree = move || usage.tree();
    let path = move || tree().path(subject());
    let kind = move || tree().node(subject()).kind;
    let folder = move || tree().node(subject()).folder;
    let kind_label = move || {
        if folder() {
            format!("Folder · mostly {}", kind().plural())
        } else {
            kind().label().to_owned()
        }
    };
    let size = move || usage.sizes.with(|s| format::bytes(s.bytes(subject())));
    let share = move || {
        let whole = usage.folder.get();
        usage
            .sizes
            .with(|s| format::share(s.bytes(subject()), s.bytes(whole)))
    };

    view! {
        row(class = "dusage-info", a11y:role = {Role::Status}) {
            box(class = "dusage-info__icon", attr:data-kind = move || Some(kind().key().to_owned())) {
                {move || view! { Lucide(icon = kind().icon(folder()), size = IconSize::Sm) }}
            }
            text(class = "dusage-info__path") {{move || path()}}
            text(class = "dusage-info__kind") {{move || kind_label()}}
            text(class = "dusage-info__num dusage-info__share") {{move || share()}}
            text(class = "dusage-info__num dusage-info__size") {{move || size()}}
        }
    }
}
