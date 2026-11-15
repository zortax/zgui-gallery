use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::{Orientation, RovingFocusProps};

use super::changed_file::ChangedFileProps;
use super::repo::Repo;

/// The files the selected commit changed, each with how many lines it added and removed.
///
/// One tab stop; the arrow keys walk the files. The list keeps its scrollbar gutter at all
/// times, so a commit with two files and one with twenty lay their rows out alike.
#[component]
pub fn ChangedFiles(repo: Repo) -> impl IntoView {
    let summary = move || {
        repo.selected_commit().map_or(String::new(), |c| {
            let n = c.files.len();
            format!(
                "{n} file{} · +{} −{}",
                if n == 1 { "" } else { "s" },
                c.added(),
                c.removed()
            )
        })
    };
    let files = move || {
        repo.selected_commit()
            .map(|c| {
                (0..c.files.len())
                    .map(|i| (c.hash.clone(), i))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };

    view! {
        column(class = "gitc-files") {
            row(class = "gitc-pane-head") {
                text(class = "gitc-pane-head__title") {"Changed files"}
                text(class = "gitc-pane-head__meta") {{move || summary()}}
            }
            box(class = "gitc-files__scroll") {
                RovingFocus(orientation = Orientation::Vertical, wrap = false, class = "gitc-files__list", a11y:role = {Role::ListBox}, a11y:label = "Changed files") {
                    for file in move || files(), key = |file: &(String, usize)| file.clone() {
                        ChangedFile(repo = repo, hash = file.0.clone(), index = file.1)
                    }
                }
            }
        }
    }
}
