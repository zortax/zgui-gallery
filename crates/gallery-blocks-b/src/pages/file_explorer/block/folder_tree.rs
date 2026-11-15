use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::format_size;
use super::files::Files;
use super::folder_node::FolderNodeProps;

/// The side panel: the folder tree from the root, and how full the disk is.
#[component]
pub fn FolderTree(files: Files) -> impl IntoView {
    let used = move || files.size_of(1);
    // A pretend 2 GB disk, so the meter moves visibly when files are duplicated or deleted.
    const DISK: u64 = 2_000_000_000;
    let percent = Signal::derive_local(move || Some(used() as f64 / DISK as f64 * 100.0));

    view! {
        column(class = "explorer-tree") {
            text(class = "explorer-tree__heading") {"Locations"}
            ScrollArea(class = "explorer-tree__scroll", label = "Folders") {
                column(class = "explorer-tree__list", a11y:role = {Role::Tree}) {
                    FolderNode(files = files, id = 1, depth = 0)
                }
            }
            column(class = "explorer-disk") {
                row(class = "explorer-disk__label") {
                    Lucide(icon = lucide::HARD_DRIVE, size = IconSize::Sm)
                    text {"Macintosh HD"}
                }
                Progress(value = percent, label = "Disk used")
                text(class = "explorer-disk__note") {
                    {move || format!("{} of {} used", format_size(used()), format_size(DISK))}
                }
            }
        }
    }
}
