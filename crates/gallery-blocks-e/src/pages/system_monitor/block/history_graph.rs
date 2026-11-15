use zgui::prelude::*;
use zgui::{component, view};

/// The frame of a history graph: gridlines, the traces stacked over them, and what the top
/// line stands for. The traces are canvases; the gridlines and the label are ordinary
/// elements, because a canvas draws no text and the theme colours the lines.
#[component]
pub fn HistoryGraph(
    /// What the top gridline stands for, written in its corner.
    #[prop(into)]
    ceiling: Signal<String, LocalStorage>,
    #[prop(into, optional)] class: Classes,
    /// The traces, drawn over one another.
    children: Children,
) -> impl IntoView {
    view! {
        box(class = "sysmon-graph", class = class) {
            column(class = "sysmon-graph__grid") {
                box(class = "sysmon-graph__line")
                box(class = "sysmon-graph__line")
                box(class = "sysmon-graph__line")
                box(class = "sysmon-graph__line")
            }
            box(class = "sysmon-graph__traces") {{children.into_view_once()}}
            text(class = "sysmon-graph__ceiling") {{move || ceiling.get()}}
            text(class = "sysmon-graph__span") {"60 s"}
        }
    }
}
