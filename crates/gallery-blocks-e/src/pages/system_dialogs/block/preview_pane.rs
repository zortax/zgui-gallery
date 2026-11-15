use zgui::prelude::*;
use zgui::{component, view};

use super::dialogs::Dialogs;
use super::files::{ENTRIES, Entry, FileKind};
use super::format::{items, long_date, size, thousands};
use super::fs::{item_count, location_of};
use super::thumbnail::ThumbnailProps;

/// The preview of the selection, in a pane of fixed width: a thumbnail, the name, the kind,
/// and the facts a file manager's properties give. With nothing selected the pane keeps its
/// sections and shows dashes, so it never changes size.
#[component]
pub fn PreviewPane(dialogs: Dialogs) -> impl IntoView {
    let chooser = dialogs.chooser;
    let picked = move || chooser.selected.get().map(|entry| (entry, ENTRIES[entry]));
    let name = move || picked().map_or("No file selected", |(_, e)| e.name);
    let kind = move || picked().map_or("—".to_owned(), |(_, e)| describe(e.kind, e.name));
    let size = move || {
        picked().map_or("—".to_owned(), |(_, e)| match e.opens {
            Some(folder) => items(item_count(folder)),
            None => size(e.size),
        })
    };
    let modified = move || picked().map_or("—".to_owned(), |(_, e)| long_date(e.modified));
    let detail_label = move || picked().map_or("Opens with", |(_, e)| detail(e).0);
    let detail_value = move || picked().map_or("—".to_owned(), |(_, e)| detail(e).1);
    let location = move || picked().map_or("—", |(entry, _)| location_of(entry));

    view! {
        column(class = "sd-preview", a11y:role = {Role::Region}, a11y:label = "Preview") {
            Thumbnail(dialogs = dialogs)
            text(class = "sd-preview__name", attr:data-empty = move || picked().is_none().then(|| "true".to_owned())) {{name}}
            text(class = "sd-preview__kind") {{kind}}
            box(class = "sd-preview__facts") {
                text(class = "sd-preview__label") {"Size"}
                text(class = "sd-preview__value") {{size}}
                text(class = "sd-preview__label") {"Modified"}
                text(class = "sd-preview__value") {{modified}}
                text(class = "sd-preview__label") {{detail_label}}
                text(class = "sd-preview__value") {{detail_value}}
                text(class = "sd-preview__label") {"Where"}
                text(class = "sd-preview__value") {{location}}
            }
        }
    }
}

/// What a file is, in words, from its kind and its extension.
fn describe(kind: FileKind, name: &str) -> String {
    let extension = name
        .rsplit_once('.')
        .map_or("", |(_, ext)| ext)
        .to_uppercase();
    match kind {
        FileKind::Folder => "Folder".to_owned(),
        FileKind::Markdown => "Markdown document".to_owned(),
        FileKind::Text => "Plain text".to_owned(),
        FileKind::Document => "OpenDocument text".to_owned(),
        FileKind::Spreadsheet => "OpenDocument spreadsheet".to_owned(),
        FileKind::Presentation => "OpenDocument presentation".to_owned(),
        FileKind::Pdf => "PDF document".to_owned(),
        FileKind::Image => format!("{extension} image"),
        FileKind::Audio => format!("{extension} audio"),
        FileKind::Video => format!("{extension} video"),
        FileKind::Archive => format!("{extension} archive"),
        FileKind::Code => "TOML configuration".to_owned(),
        FileKind::Binary => "Binary file".to_owned(),
    }
}

/// The one fact that depends on the kind: an image's size in pixels, a document's length, or
/// the app that opens it.
fn detail(entry: Entry) -> (&'static str, String) {
    match entry.kind {
        FileKind::Image => {
            let art = entry.art.map_or((0, 0), |a| (a.width, a.height));
            ("Dimensions", format!("{} × {} pixels", art.0, art.1))
        }
        FileKind::Markdown | FileKind::Text => ("Words", thousands(entry.size / 6)),
        FileKind::Pdf | FileKind::Document => {
            ("Pages", (entry.size / 40_000 + 1).min(96).to_string())
        }
        FileKind::Presentation => ("Slides", (entry.size / 400_000 + 4).min(60).to_string()),
        FileKind::Spreadsheet => ("Sheets", (entry.size / 30_000 + 1).min(12).to_string()),
        FileKind::Folder => ("Opens with", "Files".to_owned()),
        FileKind::Audio | FileKind::Video => ("Opens with", "Celluloid".to_owned()),
        FileKind::Archive => ("Opens with", "File Roller".to_owned()),
        FileKind::Code => ("Opens with", "Inkwell".to_owned()),
        FileKind::Binary => ("Opens with", "No application".to_owned()),
    }
}
