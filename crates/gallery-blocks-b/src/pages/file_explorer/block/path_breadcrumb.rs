use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Entry;
use super::files::Files;
use super::path_step::PathStepProps;

/// A step is rebuilt when its folder is renamed or stops or starts being the last.
fn key((entry, last): &(Entry, bool)) -> (u32, String, bool) {
    (entry.id, entry.name.clone(), *last)
}

/// The open folder's path. Every folder above it is a link back to it.
#[component]
pub fn PathBreadcrumb(files: Files) -> impl IntoView {
    let steps = move || {
        let path = files.path(files.current.get());
        let last = path.len().saturating_sub(1);
        path.into_iter()
            .enumerate()
            .map(|(i, e)| (e, i == last))
            .collect::<Vec<_>>()
    };

    view! {
        Breadcrumb(class = "explorer-path", label = "Location") {
            BreadcrumbList {
                for step in move || steps(), key = |step: &(Entry, bool)| key(step) {
                    PathStep(files = files, entry = step.0, last = step.1)
                }
            }
        }
    }
}
