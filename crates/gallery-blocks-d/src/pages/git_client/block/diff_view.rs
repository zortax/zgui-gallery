use std::sync::Arc;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::diff::FileDiff;
use super::diff_header::DiffHeaderProps;
use super::diff_panes::DiffPanesProps;
use super::repo::Repo;

/// Where a diff view takes its file from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiffSource {
    /// The file picked among the selected commit's.
    Commit,
    /// The file picked in the staging lists; its hunks can be staged one by one.
    Working,
}

/// One file's diff: a header with the file and the mode switch, and the hunks below.
///
/// A memo narrows the selection to the file it shows. Staging a hunk changes the working copy
/// but not the file's diff, so the memo's answer is the same and the editors stay as they are;
/// only another file builds new ones.
#[component]
pub fn DiffView(repo: Repo, source: DiffSource) -> impl IntoView {
    let file = Memo::new(move |_| -> Option<Arc<FileDiff>> {
        match source {
            DiffSource::Commit => repo
                .selected_commit()
                .and_then(|c| c.files.get(repo.selected_file.get()).cloned()),
            DiffSource::Working => repo
                .picked
                .get()
                .and_then(|picked| repo.change(&picked.path))
                .map(|change| change.file),
        }
    });
    let shown = Signal::derive_local(move || file.get());
    let empty = move || file.with(Option::is_none).then(|| "true".to_owned());
    let (title, note) = match source {
        DiffSource::Commit => (
            "No file to show",
            "This commit changes no files of its own.",
        ),
        DiffSource::Working => (
            "No file selected",
            "Select a changed file to see its hunks and stage them one by one.",
        ),
    };

    view! {
        column(class = "gitc-diff") {
            DiffHeader(repo = repo, file = shown)
            box(class = "gitc-diff__body") {
                box(class = "gitc-diff__content") {{
                    move || file.get().map(|file| view! { DiffPanes(repo = repo, file = file, source = source) }.into_view())
                }}
                // Always mounted and faded in, over the panes rather than in their place.
                box(class = "gitc-diff__empty", attr:data-on = empty) {
                    Empty {
                        EmptyHeader {
                            EmptyMedia(variant = EmptyMediaVariant::Icon) { Lucide(icon = lucide::FILE_DIFF) }
                            EmptyTitle {{title}}
                            EmptyDescription {{note}}
                        }
                    }
                }
            }
        }
    }
}
