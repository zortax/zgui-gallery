use zgui::prelude::*;
use zgui::{component, view};

use super::console::ConsoleProps;
use super::explorer::ExplorerProps;
use super::inspector::InspectorProps;
use super::layout_view::LayoutViewProps;
use super::outline::OutlineProps;
use super::panel::PanelId;
use super::preview::PreviewProps;
use super::problems::ProblemsProps;
use super::properties::PropertiesProps;
use super::scene_view::SceneViewProps;
use super::script_view::ScriptViewProps;
use super::timeline::TimelineProps;
use super::workspace::Workspace;

/// What a panel shows, wherever it is shown: in the dock, floating, or in a window.
#[component]
pub fn PanelContent(ws: Workspace, panel: PanelId) -> impl IntoView {
    match panel {
        PanelId::Scene => AnyView::new(view! { SceneView(ws = ws) }),
        PanelId::Script => AnyView::new(view! { ScriptView(ws = ws) }),
        PanelId::Explorer => AnyView::new(view! { Explorer(ws = ws) }),
        PanelId::Outline => AnyView::new(view! { Outline(ws = ws) }),
        PanelId::Properties => AnyView::new(view! { Properties(ws = ws) }),
        PanelId::Inspector => AnyView::new(view! { Inspector(ws = ws) }),
        PanelId::Console => AnyView::new(view! { Console(ws = ws) }),
        PanelId::Problems => AnyView::new(view! { Problems(ws = ws) }),
        PanelId::Preview => AnyView::new(view! { Preview(ws = ws) }),
        PanelId::Timeline => AnyView::new(view! { Timeline(ws = ws) }),
        PanelId::Layout => AnyView::new(view! { LayoutView(ws = ws) }),
    }
}
