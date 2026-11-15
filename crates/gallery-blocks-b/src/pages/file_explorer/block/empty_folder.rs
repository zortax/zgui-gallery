use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::files::Files;

/// What the open folder shows when nothing is in it, or nothing matches the search.
#[component]
pub fn EmptyFolder(files: Files) -> impl IntoView {
    let searching = move || !files.query.with(String::is_empty);

    view! {
        Empty(class = "explorer-empty") {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) {
                    Lucide(icon = lucide::FOLDER_OPEN)
                }
                EmptyTitle {
                    {move || if searching() { "Nothing matches" } else { "This folder is empty" }}
                }
                EmptyDescription {
                    {move || if searching() {
                        "Try a shorter name, or clear the search."
                    } else {
                        "Duplicate something into it, or pick another folder."
                    }}
                }
            }
        }
    }
}
