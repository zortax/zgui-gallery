use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{FILES, PROJECT};
use super::panel_bar::PanelBarProps;
use super::tree_list::{TreeItem, TreeListProps};
use super::workspace::Workspace;

/// The project's files. The two that have a document panel open it on a double click or Enter.
#[component]
pub fn Explorer(ws: Workspace) -> impl IntoView {
    let (dock, studio) = (ws.dock, ws.studio);
    let items = FILES
        .iter()
        .map(|f| TreeItem {
            id: f.id,
            parent: f.parent,
            label: f.name,
            icon: f.icon,
            note: (f.id == 16).then_some("M"),
        })
        .collect();
    let open_file = UnsyncCallback::new(move |id: u32| {
        if let Some(panel) = FILES.iter().find(|f| f.id == id).and_then(|f| f.opens) {
            dock.show(panel);
        }
    });
    let collapse =
        move |_: &mut EventCx<'_, events::Click>| studio.files_open.update(|o| o.clear());

    view! {
        column(class = "dockw-pane") {
            PanelBar(title = PROJECT) {
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconXs, a11y:label = "Collapse all", on:click = collapse) {
                    Lucide(icon = lucide::LIST_COLLAPSE)
                }
            }
            TreeList(
                items = items,
                open = studio.files_open,
                selected = Signal::derive_local(move || studio.file.get()),
                on_select = UnsyncCallback::new(move |id| studio.file.set(id)),
                on_activate = open_file,
                label = "Project files"
            )
        }
    }
}
