use zgui::prelude::*;
use zgui::{component, view};

use super::data::{Accessory, Detail, ENTRIES};
use super::entry_head::EntryHeadProps;
use super::latch::latch_entry;
use super::meta_row::MetaRowProps;
use super::state::{Current, Runner};

fn command(current: &Current) -> Option<usize> {
    match current {
        Current::Entry(i) if matches!(ENTRIES[*i].detail, Detail::Command { .. }) => Some(*i),
        _ => None,
    }
}

/// A launcher command: what it does, where it comes from and its hotkey.
#[component]
pub fn CommandPreview(runner: Runner) -> impl IntoView {
    let pick = latch_entry(runner.current, command);
    let entry = move || &ENTRIES[pick.get()];
    let hotkey = Signal::derive_local(move || match entry().accessory {
        Accessory::Keys(keys) => keys.join(" + "),
        Accessory::Label(_) => "None".to_owned(),
    });
    let extension = Signal::derive_local(move || match entry().detail {
        Detail::Command { extension, .. } => extension.to_owned(),
        _ => String::new(),
    });

    let shown = move || Some(runner.current.with(command).is_some().to_string());

    view! {
        column(class = "launcher-pv", attr:data-shown = shown) {
            EntryHead(entry = pick, kind = "Command")
            text(class = "launcher-pv__desc") {{move || match entry().detail {
                Detail::Command { description, .. } => description,
                _ => "",
            }}}
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Information"}
                MetaRow(label = "Extension", value = extension)
                MetaRow(label = "Hotkey", value = hotkey)
                MetaRow(label = "Runs", value = Signal::derive_local(|| "In the background".to_owned()))
            }
        }
    }
}
