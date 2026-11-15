use zgui::prelude::*;
use zgui::{component, view};
use zgui_flow::prelude::*;

const CSS: &str = include_str!("flow.css");

/// A small build pipeline.
fn graph() -> Graph {
    let arrow = Marker::new(MarkerKind::ArrowClosed);
    Graph::new()
        .with_node(
            Node::new("push", (0.0, 0.0))
                .kind(NodeKind::input())
                .label("git push"),
        )
        .with_node(Node::new("lint", (-200.0, 110.0)).label("Lint"))
        .with_node(Node::new("test", (0.0, 110.0)).label("Test"))
        .with_node(Node::new("build", (200.0, 110.0)).label("Build"))
        .with_node(Node::new("review", (-100.0, 230.0)).label("Review"))
        .with_node(Node::new("bundle", (200.0, 230.0)).label("Bundle"))
        .with_node(
            Node::new("deploy", (50.0, 350.0))
                .kind(NodeKind::output())
                .label("Deploy"),
        )
        .with_edge(Edge::new("e1", "push", "lint"))
        .with_edge(Edge::new("e2", "push", "test").animated(true))
        .with_edge(Edge::new("e3", "push", "build"))
        .with_edge(Edge::new("e4", "lint", "review").kind(EdgeKind::smooth_step()))
        .with_edge(Edge::new("e5", "test", "review").label("green"))
        .with_edge(Edge::new("e6", "build", "bundle"))
        .with_edge(Edge::new("e7", "review", "deploy").marker_end(arrow))
        .with_edge(Edge::new("e8", "bundle", "deploy").marker_end(arrow))
}

#[component]
pub fn FlowBasic() -> impl IntoView {
    install_stylesheet("example-flow", CSS);
    // Inside a scrolling page the wheel scrolls the page; Ctrl and the wheel zoom the flow.
    let mut config = FlowConfig::default();
    config.zoom.scroll_modifier = Some(Modifiers::CONTROL);

    view! {
        Flow(graph = graph(), config = config, fit_view = true, class = "flow-example") {
            Background()
            Controls()
            MiniMap()
        }
    }
}
