use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::commit_details::CommitDetailsProps;
use super::commit_list::CommitListProps;
use super::repo::Repo;

/// The history: every commit on its lane above, the selected one in full below.
#[component]
pub fn HistoryView(repo: Repo) -> impl IntoView {
    view! {
        ResizablePanelGroup(direction = Orientation::Vertical, label = "History and commit", class = "gitc-history") {
            ResizablePanel(default_size = 48.0, min_size = 24.0, label = "Commits") {
                CommitList(repo = repo)
            }
            ResizableHandle(label = "Resize the commit pane")
            ResizablePanel(default_size = 52.0, min_size = 30.0, label = "Commit") {
                CommitDetails(repo = repo)
            }
        }
    }
}
