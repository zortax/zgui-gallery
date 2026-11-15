use zgui::prelude::*;
use zgui::{component, view};
use zgui_flow::prelude::*;

const CSS: &str = include_str!("flow.css");

/// One source, one target below it, and an edge between them.
fn pair(graph: &mut Graph, id: &str, x: f64, y: f64, edge: Edge) {
    let source = Node::new(format!("{id}-s"), (x, y)).label(id);
    let target = Node::new(format!("{id}-t"), (x + 50.0, y + 140.0)).label("target");
    graph.insert_node(source).expect("ids are unique");
    graph.insert_node(target).expect("ids are unique");
    graph.insert_edge(edge).expect("both ends exist");
}

fn graph() -> Graph {
    let mut graph = Graph::new();
    let arrow = Marker::new(MarkerKind::ArrowClosed);
    let kinds = [
        EdgeKind::bezier(),
        EdgeKind::simple_bezier(),
        EdgeKind::straight(),
        EdgeKind::step(),
        EdgeKind::smooth_step(),
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        let id = kind.as_str().to_owned();
        let edge = Edge::new(&*id, format!("{id}-s"), format!("{id}-t"))
            .kind(kind)
            .label(&id)
            .marker_end(arrow);
        pair(&mut graph, &id, i as f64 * 180.0, 0.0, edge);
    }

    let y = 270.0;
    let animated = Edge::new("animated", "animated-s", "animated-t")
        .kind(EdgeKind::smooth_step())
        .animated(true)
        .label("animated")
        .marker_end(arrow);
    pair(&mut graph, "animated", 0.0, y, animated);
    let open = Edge::new("markers", "markers-s", "markers-t")
        .marker_start(Marker::new(MarkerKind::Dot))
        .marker_end(Marker::new(MarkerKind::Arrow))
        .label("dot → arrow");
    pair(&mut graph, "markers", 180.0, y, open);
    let sized = Edge::new("sized", "sized-s", "sized-t")
        .kind(EdgeKind::straight())
        .marker_start(arrow.sized(14.0))
        .marker_end(arrow.sized(14.0))
        .label("both ends");
    pair(&mut graph, "sized", 360.0, y, sized);
    let routed = Edge::new("orthogonal", "orthogonal-s", "orthogonal-t")
        .kind(EdgeKind::orthogonal())
        .label("routed")
        .marker_end(arrow);
    pair(&mut graph, "orthogonal", 540.0, y, routed);
    let obstacle = Node::new("obstacle", (560.0, y + 70.0))
        .label("obstacle")
        .connectable(false);
    graph.insert_node(obstacle).expect("ids are unique");
    graph
}

#[component]
pub fn FlowEdgeTypes() -> impl IntoView {
    install_stylesheet("example-flow", CSS);
    let mut config = FlowConfig::default();
    config.zoom.scroll_modifier = Some(Modifiers::CONTROL);

    view! {
        Flow(graph = graph(), config = config, fit_view = true, class = "flow-example") {
            Background(variant = BackgroundVariant::Lines, gap = 40.0)
            Controls()
        }
    }
}
