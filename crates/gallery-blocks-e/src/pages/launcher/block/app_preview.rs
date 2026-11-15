use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Detail, ENTRIES};
use super::entry_head::EntryHeadProps;
use super::latch::latch_entry;
use super::meta_row::MetaRowProps;
use super::state::{Current, Runner};

fn app(current: &Current) -> Option<usize> {
    match current {
        Current::Entry(i) if matches!(ENTRIES[*i].detail, Detail::App { .. }) => Some(*i),
        _ => None,
    }
}

/// An application: what it is for, what can be done with it, and its version and category.
#[component]
pub fn AppPreview(runner: Runner) -> impl IntoView {
    let pick = latch_entry(runner.current, app);
    let entry = move || &ENTRIES[pick.get()];
    // What it is for, its version and its category.
    let facts = move || match entry().detail {
        Detail::App {
            description,
            version,
            category,
            ..
        } => (description, version, category),
        _ => ("", "", ""),
    };
    let opened = Signal::derive_local(move || {
        if runner.launched.with(|l| l.contains(&pick.get())) {
            "Just now".to_owned()
        } else if let Detail::App { opened, .. } = entry().detail {
            opened.to_owned()
        } else {
            String::new()
        }
    });

    let shown = move || Some(runner.current.with(app).is_some().to_string());

    view! {
        column(class = "launcher-pv", attr:data-shown = shown) {
            EntryHead(entry = pick, kind = "Application")
            text(class = "launcher-pv__desc") {{move || facts().0}}
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Actions"}
                PvAction(label = "Open", keys = &["↵"])
                PvAction(label = "Open in New Window", keys = &["Ctrl", "↵"])
                PvAction(label = "Show in Files", keys = &["Ctrl", "Shift", "O"])
            }
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Information"}
                MetaRow(label = "Version", value = Signal::derive_local(move || facts().1.to_owned()))
                MetaRow(label = "Category", value = Signal::derive_local(move || facts().2.to_owned()))
                MetaRow(label = "Last opened", value = opened)
            }
        }
    }
}

/// One of an app's actions in its preview, with its shortcut.
#[component]
fn PvAction(label: &'static str, keys: &'static [&'static str]) -> impl IntoView {
    view! {
        row(class = "launcher-meta") {
            text(class = "launcher-meta__label") {{label}}
            KbdGroup {
                for key in move || keys.to_vec(), key = |k: &&str| *k {
                    Kbd {{key}}
                }
            }
        }
    }
}
