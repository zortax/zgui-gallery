use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::chooser::SortKey;
use super::dialogs::Dialogs;

/// The header's height, in CSS pixels, as `block.css` sets it; the list keeps rows clear of it
/// when it scrolls one into view.
pub const HEADER_HEIGHT: f32 = 30.0;

/// The column headers. Pressing one sorts by it, pressing it again turns the order round.
#[component]
pub fn ListHeader(dialogs: Dialogs) -> impl IntoView {
    view! {
        row(class = "sd-list-head", a11y:role = {Role::Row}) {
            SortHeader(dialogs = dialogs, key = SortKey::Name, label = "Name")
            SortHeader(dialogs = dialogs, key = SortKey::Size, label = "Size")
            SortHeader(dialogs = dialogs, key = SortKey::Modified, label = "Modified")
        }
    }
}

/// One column header. Its arrows, up and down, share one slot beside the label, and only
/// the sorted column shows one, so sorting never moves a label.
#[component]
fn SortHeader(dialogs: Dialogs, key: SortKey, label: &'static str) -> impl IntoView {
    let chooser = dialogs.chooser;
    let arrow = move |up: bool| {
        move || {
            let (current, ascending) = chooser.sort.get();
            Some((current == key && ascending == up).to_string())
        }
    };
    let sorted = move || {
        let (current, ascending) = chooser.sort.get();
        if current != key {
            "none"
        } else if ascending {
            "ascending"
        } else {
            "descending"
        }
    };

    view! {
        control(
            class = "sd-list-head__cell",
            attr:data-column = format!("{key:?}").to_lowercase(),
            attr:data-sorted = move || Some(sorted().to_owned()),
            tabindex = Focus::Sequential,
            a11y:role = {Role::ColumnHeader},
            a11y:label = move || format!("{label}, sorted {}", sorted()),
            on:click = move |_| chooser.sort_by(key)
        ) {
            text(class = "sd-list-head__label") {{label}}
            stack(class = "sd-list-head__arrows") {
                box(class = "sd-list-head__arrow", attr:data-on = arrow(true)) {
                    Lucide(icon = lucide::CHEVRON_UP, size = IconSize::Sm)
                }
                box(class = "sd-list-head__arrow", attr:data-on = arrow(false)) {
                    Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
                }
            }
        }
    }
}
