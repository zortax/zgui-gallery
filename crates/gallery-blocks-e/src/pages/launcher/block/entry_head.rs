use zgui::prelude::*;
use zgui::{component, view};

use super::data::ENTRIES;
use super::entry_icon::EntryIconProps;

/// The top of an app's, a command's or a quicklink's preview: its icon, large, its name and
/// what kind of thing it is.
#[component]
pub fn EntryHead(entry: Signal<usize, LocalStorage>, kind: &'static str) -> impl IntoView {
    let item = move || &ENTRIES[entry.get()];

    view! {
        row(class = "launcher-pv__head") {
            EntryIcon(
                icon = Signal::derive_local(move || item().icon),
                tint = Signal::derive_local(move || item().tint),
                large = true
            )
            column(class = "launcher-pv__titles") {
                text(class = "launcher-pv__title") {{move || item().title}}
                text(class = "launcher-pv__subtitle") {{kind}}
            }
        }
    }
}
