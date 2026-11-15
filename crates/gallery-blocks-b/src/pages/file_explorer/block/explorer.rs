use zgui::prelude::*;
use zgui::{component, view};

use super::data::{self, START};
use super::details_panel::DetailsPanelProps;
use super::file_view::FileViewProps;
use super::files::Files;
use super::folder_tree::FolderTreeProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;

/// A file explorer: a folder tree, the open folder as a grid or a list, and the details of
/// what is selected.
#[component]
pub fn Explorer() -> impl IntoView {
    install_stylesheet("block-file-explorer", include_str!("block.css"));
    let files = Files::new(data::entries(), START);

    view! {
        column(class = "explorer") {
            Toolbar(files = files)
            row(class = "explorer__body") {
                FolderTree(files = files)
                FileView(files = files)
                DetailsPanel(files = files)
            }
            StatusBar(files = files)
        }
    }
}
