use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Entry;
use super::files::Files;

/// One folder of the path: the current page when it is the open folder, otherwise a link
/// back to it and a separator.
#[component]
pub fn PathStep(files: Files, entry: Entry, last: bool) -> impl IntoView {
    let id = entry.id;
    if last {
        return AnyView::new(view! {
            BreadcrumbItem { BreadcrumbPage {{entry.name}} }
        });
    }
    AnyView::new(view! {
        BreadcrumbItem {
            BreadcrumbLink(on:click = move |_| files.open(id)) {{entry.name}}
        }
        BreadcrumbSeparator()
    })
}
