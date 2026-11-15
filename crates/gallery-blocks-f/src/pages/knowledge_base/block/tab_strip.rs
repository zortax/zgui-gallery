use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::active_item::ActiveItem;
use super::kb::{Kb, Place};
use super::keys::on_tabs_key;
use super::note_tab::NoteTabProps;
use super::tool_button::ToolButtonProps;

/// Back and forward, the graph's tab, and a tab for each open note.
///
/// Tabs share the strip's width and shrink as more open, with their titles ellipsized, so a
/// rename or a longer title never moves another tab. The strip is one stop for Tab: the arrows
/// switch tabs while it keeps the focus.
#[component]
pub fn TabStrip(kb: Kb) -> impl IntoView {
    let item = ActiveItem::new();
    let graph = NodeRef::new();
    let on_graph = move || kb.place.get() == Place::Graph;
    item.track(graph, on_graph);

    view! {
        row(class = "kb-tabs") {
            row(class = "kb-tabs__nav") {
                ToolButton(
                    icon = lucide::ARROW_LEFT,
                    label = "Back",
                    keys = "Ctrl+Alt+←",
                    disabled = Signal::derive_local(move || !kb.can_go_back()),
                    on_press = move || kb.go_back()
                )
                ToolButton(
                    icon = lucide::ARROW_RIGHT,
                    label = "Forward",
                    keys = "Ctrl+Alt+→",
                    disabled = Signal::derive_local(move || !kb.can_go_forward()),
                    on_press = move || kb.go_forward()
                )
            }
            row(
                class = "kb-tabs__list",
                tabindex = Focus::Sequential,
                a11y:role = {Role::TabList},
                a11y:label = "Open notes",
                a11y:active_descendant = move || item.id(),
                on:key_down = move |ev| on_tabs_key(kb, ev)
            ) {
                row(
                    node_ref = graph,
                    class = "kb-tab",
                    attr:data-kind = {Some("graph".to_owned())},
                    attr:data-active = move || on_graph().then(|| "true".to_owned()),
                    a11y:role = {Role::Tab},
                    a11y:label = "Graph view",
                    a11y:selected = on_graph,
                    on:click = move |_| kb.show_graph()
                ) {
                    Lucide(icon = lucide::WAYPOINTS, size = IconSize::Sm, class = "kb-tab__icon")
                    text(class = "kb-tab__title") {"Graph"}
                }
                for id in move || kb.tabs.get(), key = |id: &u32| *id {
                    NoteTab(kb = kb, id = id, item = item)
                }
            }
            ToolButton(icon = lucide::PLUS, label = "New note", keys = "Ctrl+N", on_press = move || kb.new_note())
        }
    }
}
