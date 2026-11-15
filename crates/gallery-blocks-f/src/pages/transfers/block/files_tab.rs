use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::client::Client;
use super::file_row::{FILE_ROW_H, FileRowProps};
use super::file_tree::{Entry, entries};

/// The files of the selected transfer as a tree, each with its size, how much of it is there
/// and a priority: skip it, fetch it, or fetch it first. A folder's priority sets everything
/// in it.
///
/// Rows have one height and are placed by `translateY`, so folding a folder slides the rows
/// under it up instead of making them jump.
#[component]
pub fn FilesTab(client: Client) -> impl IntoView {
    let all = Memo::new(move |_| {
        client
            .with_selected(|t| entries(&t.spec))
            .unwrap_or_default()
    });
    // The entries that show, in order: none inside a folded folder.
    let shown = Memo::new(move |_| {
        let folded = client.folded.get();
        all.with(|all| {
            all.iter()
                .filter(|e| !folded.iter().any(|f| e.inside(f)))
                .map(|e| e.path.clone())
                .collect::<Vec<_>>()
        })
    });
    let height = move || Some(format!("{}px", shown.with(Vec::len) as f32 * FILE_ROW_H));

    view! {
        column(class = "xfer-table xfer-files", a11y:role = {Role::Tree}, a11y:label = "Files") {
            row(class = "xfer-table__head") {
                text(class = "xfer-cell", attr:data-column = "file") {"Name"}
                text(class = "xfer-cell xfer-cell--end", attr:data-column = "fsize") {"Size"}
                text(class = "xfer-cell", attr:data-column = "fdone") {"Progress"}
                text(class = "xfer-cell", attr:data-column = "fprio") {"Priority"}
            }
            box(class = "xfer-table__scroll") {
                box(class = "xfer-files__rows", style:height = height) {
                    for entry in move || all.get(), key = |e: &Entry| (e.transfer, e.path.clone()) {
                        FileRow(client = client, entry = entry, shown = shown)
                    }
                }
            }
            box(class = "xfer-table__empty", attr:data-shown = move || client.selected.get().is_none().then(|| "true".to_owned())) {
                "Select a transfer to see its files."
            }
        }
    }
}
