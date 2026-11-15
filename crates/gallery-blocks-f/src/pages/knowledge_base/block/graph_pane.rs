use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_flow::prelude::*;
use zgui_ui::prelude::*;

use super::graph_edge::LinkEdgeProps;
use super::graph_node::GraphNodeProps;
use super::kb::Kb;

/// What the graph's force layout is asked for: links about as long as a label is wide, and
/// enough push between notes that labels rarely overlap. The seed makes it the same every time.
fn force() -> Force {
    Force::new()
        .seed(11)
        .link_distance(110.0)
        .charge(-520.0)
        .gravity(0.06)
        .iterations(400)
}

fn node_id(id: u32) -> String {
    format!("n{id}")
}

fn edge_id(a: u32, b: u32) -> String {
    format!("n{a}-n{b}")
}

fn note_node(id: u32, at: (f64, f64)) -> Node<u32> {
    Node::with_data(node_id(id), at, id)
        .kind("note")
        .connectable(false)
        .deletable(false)
}

fn link_edge(a: u32, b: u32) -> Edge<()> {
    Edge::new(edge_id(a, b), node_id(a), node_id(b))
        .kind(EdgeKind::straight())
        .selectable(false)
        // The vault removes an edge when its last link goes; nothing in the pane can.
        .deletable(true)
}

/// The notes on a circle, before the layout spreads them out by their links.
fn graph(kb: Kb) -> Graph<u32, ()> {
    let ids: Vec<u32> = kb
        .notes
        .with_untracked(|notes| notes.iter().map(|n| n.id).collect());
    let mut graph = Graph::new();
    let count = ids.len().max(1) as f64;
    for (i, &id) in ids.iter().enumerate() {
        let angle = i as f64 / count * core::f64::consts::TAU;
        let at = (angle.cos() * 300.0, angle.sin() * 220.0);
        graph = graph.with_node(note_node(id, at));
    }
    for (a, b) in kb.index.with_untracked(|index| index.edges()) {
        graph = graph.with_edge(link_edge(a, b));
    }
    graph
}

/// The vault as a graph: a node per note, sized by how linked it is, and an edge per link.
/// Pressing a node opens its note; the open note is lit, and so are the notes it links with.
/// The graph follows the vault: a new note, a new link or a removed one appears in it at once.
#[component]
pub fn GraphPane(kb: Kb, active: Signal<bool, LocalStorage>) -> impl IntoView {
    let mut config = FlowConfig::diagram();
    config.nodes.draggable = true;
    config.zoom.scroll_modifier = None;
    let flow = FlowHandle::with_config(graph(kb), config);
    flow.set_events(
        FlowEvents::new()
            // The first layout is not animated: the graph is still behind the editor, so nobody
            // would see the nodes travel. Re-arrange animates nodes dragged away back into it.
            .on_init(move |()| {
                let settled = LayoutOptions {
                    animate: false,
                    fit_view: true,
                };
                flow.layout_with(force(), settled);
            })
            .on_node_click(move |pointer: NodePointer| {
                if pointer.button.is_none_or(|b| b == PointerButton::Primary)
                    && let Some(id) = flow.node_data(&pointer.node)
                {
                    kb.hovered.set(None);
                    if pointer.modifiers.primary() {
                        kb.open_in_tab(id);
                    } else {
                        kb.open(id);
                    }
                }
            }),
    );
    kb.graph.set_value(Some(flow));
    let sync = RenderEffect::new(move |_| {
        let edges = kb.index.with(|index| index.edges());
        let ids: Vec<u32> = kb.notes.with(|notes| notes.iter().map(|n| n.id).collect());
        sync_graph(flow, &ids, &edges);
    });
    on_cleanup_local(move || drop(sync));

    let types = NodeTypes::new().with(
        "note",
        move |props| view! { GraphNode(kb = kb, props = props) },
    );
    let edge_types = EdgeTypes::new().view(
        EdgeKind::straight(),
        move |props| view! { LinkEdge(kb = kb, props = props) },
    );
    let counts = move || {
        let notes = kb.note_count();
        let links = kb.index.with(|index| index.edges().len());
        format!("{notes} notes · {links} links")
    };

    view! {
        box(class = "kb-graph-pane", attr:data-active = move || active.get().then(|| "true".to_owned())) {
            Flow(
                handle = flow,
                node_types = types,
                edge_types = edge_types,
                fit_view = true,
                class = "kb-graph",
                a11y:label = "Graph of the vault"
            ) {
                Background(variant = BackgroundVariant::Dots, gap = 22.0)
                Controls()
                Panel(position = PanelPosition::TopLeft) {
                    column(class = "kb-graph__legend") {
                        row(class = "kb-graph__heading") {
                            Lucide(icon = lucide::WAYPOINTS, size = IconSize::Sm)
                            text {"Graph view"}
                        }
                        text(class = "kb-graph__counts") {{counts}}
                    }
                }
                Panel(position = PanelPosition::TopRight) {
                    Button(
                        size = ButtonSize::Sm,
                        variant = ButtonVariant::Outline,
                        class = "kb-graph__arrange",
                        on:click = move |_| flow.layout(force())
                    ) {
                        Lucide(icon = lucide::SHUFFLE, size = IconSize::Sm)
                        "Re-arrange"
                    }
                }
            }
        }
    }
}

/// Adds the notes and links the graph does not have yet, and removes the links that are gone.
/// Notes are never removed: this vault cannot delete one.
fn sync_graph(flow: FlowHandle<u32, ()>, ids: &[u32], edges: &[(u32, u32)]) {
    let have_nodes = flow.node_ids();
    let have_edges = flow.edge_ids();
    let new_nodes: Vec<Node<u32>> = ids
        .iter()
        .filter(|&&id| !have_nodes.iter().any(|n| n.as_str() == node_id(id)))
        .map(|&id| {
            // A new note appears beside the first note it links with, or in the middle.
            let near = edges
                .iter()
                .find_map(|&(a, b)| match (a == id, b == id) {
                    (true, _) => Some(b),
                    (_, true) => Some(a),
                    _ => None,
                })
                .and_then(|other| flow.node_position(&node_id(other).into()));
            let at = near.map_or((0.0, 0.0), |p| (p.x + 60.0, p.y + 60.0));
            note_node(id, at)
        })
        .collect();
    let new_edges: Vec<Edge<()>> = edges
        .iter()
        .filter(|&&(a, b)| !have_edges.iter().any(|e| e.as_str() == edge_id(a, b)))
        .map(|&(a, b)| link_edge(a, b))
        .collect();
    let gone_edges: Vec<_> = have_edges
        .into_iter()
        .filter(|e| !edges.iter().any(|&(a, b)| e.as_str() == edge_id(a, b)))
        .collect();
    if !gone_edges.is_empty() {
        flow.delete(&[], &gone_edges);
    }
    if !new_nodes.is_empty() || !new_edges.is_empty() {
        flow.add(new_nodes, new_edges);
    }
}

impl Kb {
    /// Brings the graph to the front, centred on a note.
    pub fn reveal_in_graph(self, id: u32) {
        self.show_graph();
        if let Some(flow) = self.graph.get_value() {
            flow.center_on_node(&node_id(id).into(), None);
        }
    }
}
