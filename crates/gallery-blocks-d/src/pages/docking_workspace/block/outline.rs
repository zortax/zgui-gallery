use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::scene;
use super::panel::PanelId;
use super::panel_bar::PanelBarProps;
use super::tree_list::{TreeItem, TreeListProps};
use super::workspace::Workspace;

/// The scene's nodes. Selecting one selects it everywhere: in the scene, the properties and
/// the timeline. A hidden node is listed dimmed.
#[component]
pub fn Outline(ws: Workspace) -> impl IntoView {
    let (dock, studio) = (ws.dock, ws.studio);
    let items = scene()
        .iter()
        .map(|n| TreeItem {
            id: n.id,
            parent: n.parent,
            label: n.name,
            icon: n.kind.icon(),
            note: Some(n.kind.name()),
        })
        .collect();
    let hidden = Signal::derive_local(move || {
        studio.nodes.with(|n| {
            n.iter()
                .filter(|n| !n.visible)
                .map(|n| n.id)
                .collect::<Vec<_>>()
        })
    });
    let expand = move |_: &mut EventCx<'_, events::Click>| studio.outline_open.set([1, 9].into());

    view! {
        column(class = "dockw-pane") {
            PanelBar(title = "title_screen.scene") {
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconXs, a11y:label = "Expand all", on:click = expand) {
                    Lucide(icon = lucide::LIST_TREE)
                }
            }
            TreeList(
                items = items,
                open = studio.outline_open,
                selected = Signal::derive_local(move || studio.selected.get()),
                on_select = UnsyncCallback::new(move |id| studio.selected.set(id)),
                on_activate = UnsyncCallback::new(move |_| dock.show(PanelId::Scene)),
                label = "Scene nodes",
                muted = hidden
            )
        }
    }
}
