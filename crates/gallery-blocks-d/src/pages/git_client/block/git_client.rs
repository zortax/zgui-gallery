use zgui::prelude::*;
use zgui::{component, view};

use super::changes_view::ChangesViewProps;
use super::history_view::HistoryViewProps;
use super::repo::{Repo, View};
use super::sidebar::SidebarProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;

/// A desktop Git client: the refs on the left, the working copy or the history in the middle,
/// and where the branch stands at the bottom.
#[component]
pub fn GitClient() -> impl IntoView {
    install_stylesheet("block-git-client", include_str!("block.css"));
    let repo = Repo::new();
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        column(class = "gitc") {
            Toolbar(repo = repo)
            row(class = "gitc__body") {
                Sidebar(repo = repo)
                // Both views are always mounted in one cell: switching cross-fades them, and
                // each keeps its scroll position, its selection and its diff while hidden.
                stack(class = "gitc__main") {
                    box(
                        class = "gitc__view gitc__view--changes",
                        attr:data-on = move || on(repo.view.get() == View::Changes)
                    ) {
                        ChangesView(repo = repo)
                    }
                    box(
                        class = "gitc__view gitc__view--history",
                        attr:data-on = move || on(repo.view.get() == View::History)
                    ) {
                        HistoryView(repo = repo)
                    }
                }
            }
            StatusBar(repo = repo)
        }
    }
}
