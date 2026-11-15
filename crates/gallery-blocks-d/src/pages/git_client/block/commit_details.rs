use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::changed_files::ChangedFilesProps;
use super::commit_meta::CommitMetaProps;
use super::diff_view::{DiffSource, DiffViewProps};
use super::repo::Repo;

/// The selected commit: who and when, the message, the files it changed, and the diff of the
/// file picked among them.
#[component]
pub fn CommitDetails(repo: Repo) -> impl IntoView {
    view! {
        ResizablePanelGroup(direction = Orientation::Horizontal, label = "Commit and diff", class = "gitc-details") {
            ResizablePanel(default_size = 36.0, min_size = 26.0, max_size = 55.0, label = "Commit") {
                column(class = "gitc-details__info") {
                    CommitMeta(repo = repo)
                    ChangedFiles(repo = repo)
                }
            }
            ResizableHandle(label = "Resize the diff")
            ResizablePanel(default_size = 64.0, min_size = 40.0, label = "Diff") {
                DiffView(repo = repo, source = DiffSource::Commit)
            }
        }
    }
}
