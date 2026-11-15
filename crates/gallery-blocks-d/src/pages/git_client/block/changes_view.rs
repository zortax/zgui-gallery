use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::composer::ComposerProps;
use super::diff_view::{DiffSource, DiffViewProps};
use super::repo::Repo;
use super::staging_lists::StagingListsProps;

/// The working copy: what changed, staged and not, the diff of the file picked, and the
/// message the next commit gets.
#[component]
pub fn ChangesView(repo: Repo) -> impl IntoView {
    view! {
        column(class = "gitc-changes") {
            ResizablePanelGroup(direction = Orientation::Horizontal, label = "Changes and diff", class = "gitc-changes__top") {
                ResizablePanel(default_size = 30.0, min_size = 24.0, max_size = 55.0, label = "Changes") {
                    StagingLists(repo = repo)
                }
                ResizableHandle(label = "Resize the diff")
                ResizablePanel(default_size = 70.0, min_size = 40.0, label = "Diff") {
                    DiffView(repo = repo, source = DiffSource::Working)
                }
            }
            Composer(repo = repo)
        }
    }
}
