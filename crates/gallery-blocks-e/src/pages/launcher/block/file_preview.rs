use zgui::prelude::*;
use zgui::{component, view};

use super::data::{Detail, ENTRIES, Thumb};
use super::latch::latch_entry;
use super::meta_row::MetaRowProps;
use super::state::{Current, Runner};
use super::thumbnail::ThumbnailProps;

fn file(current: &Current) -> Option<usize> {
    match current {
        Current::Entry(i) if matches!(ENTRIES[*i].detail, Detail::File { .. }) => Some(*i),
        _ => None,
    }
}

/// A file: a thumbnail of fixed size, its name and what the file system knows about it.
#[component]
pub fn FilePreview(runner: Runner) -> impl IntoView {
    let pick = latch_entry(runner.current, file);
    let entry = move || &ENTRIES[pick.get()];
    // What the file system knows: its kind, size, pixel size and when it changed.
    let facts = move || match entry().detail {
        Detail::File {
            kind,
            size,
            dimensions,
            modified,
            ..
        } => (kind, size, dimensions.unwrap_or("—"), modified),
        _ => ("", "", "", ""),
    };
    let fact =
        move |f: fn((&'static str, &'static str, &'static str, &'static str)) -> &'static str| {
            Signal::derive_local(move || f(facts()).to_owned())
        };
    let thumb = Signal::derive_local(move || match entry().detail {
        Detail::File { thumb, .. } => thumb,
        _ => Thumb::Document,
    });

    let shown = move || Some(runner.current.with(file).is_some().to_string());

    view! {
        column(class = "launcher-pv", attr:data-shown = shown) {
            Thumbnail(thumb = thumb)
            column(class = "launcher-pv__titles") {
                text(class = "launcher-pv__title") {{move || entry().title}}
                text(class = "launcher-pv__subtitle") {{move || entry().subtitle}}
            }
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Information"}
                MetaRow(label = "Kind", value = fact(|f| f.0))
                MetaRow(label = "Size", value = fact(|f| f.1))
                MetaRow(label = "Dimensions", value = fact(|f| f.2))
                MetaRow(label = "Modified", value = fact(|f| f.3))
            }
        }
    }
}
