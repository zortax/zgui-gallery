use zgui::prelude::*;
use zgui::{component, view};

use super::data::{Detail, ENTRIES};
use super::entry_head::EntryHeadProps;
use super::latch::latch_entry;
use super::meta_row::MetaRowProps;
use super::state::{Current, Runner};

fn link(current: &Current) -> Option<usize> {
    match current {
        Current::Entry(i) if matches!(ENTRIES[*i].detail, Detail::Link { .. }) => Some(*i),
        _ => None,
    }
}

/// A quicklink: the address it opens, with any `{query}` it takes, and where.
#[component]
pub fn LinkPreview(runner: Runner) -> impl IntoView {
    let pick = latch_entry(runner.current, link);
    let entry = move || &ENTRIES[pick.get()];
    // The address, the app it opens in, and what it is for.
    let parts = move || match entry().detail {
        Detail::Link {
            url,
            opens_in,
            description,
        } => (url, opens_in, description),
        _ => ("", "", ""),
    };
    let takes = move || {
        if parts().0.contains("{query}") {
            "Yes, after its name"
        } else {
            "No"
        }
        .to_owned()
    };

    let shown = move || Some(runner.current.with(link).is_some().to_string());

    view! {
        column(class = "launcher-pv", attr:data-shown = shown) {
            EntryHead(entry = pick, kind = "Quicklink")
            box(class = "launcher-pv__code") {
                text {{move || parts().0}}
            }
            text(class = "launcher-pv__desc") {{move || parts().2}}
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Information"}
                MetaRow(label = "Opens in", value = Signal::derive_local(move || parts().1.to_owned()))
                MetaRow(label = "Takes text", value = Signal::derive_local(takes))
            }
        }
    }
}
