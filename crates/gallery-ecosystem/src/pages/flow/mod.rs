//! The zgui-flow page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::auto_layout::FlowAutoLayoutProps;
use examples::basic::FlowBasicProps;
use examples::custom_nodes::FlowCustomNodesProps;
use examples::edge_types::FlowEdgeTypesProps;
use examples::workflow::FlowWorkflowProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FLOW_PROPS: &[PropDoc] = &[
    prop!(
        "graph",
        "Graph<N, E>",
        "—",
        "The initial nodes and edges."
    ),
    prop!(
        "handle",
        "FlowHandle<N, E>",
        "—",
        "A handle for controlling the flow from outside. Use instead of graph."
    ),
    prop!(
        "config",
        "FlowConfig",
        "default",
        "Pan, zoom, snapping, connecting, selection, keys and motion."
    ),
    prop!(
        "events",
        "FlowEvents<N, E>",
        "—",
        "on_init, on_connect, on_nodes_change, on_selection_change and more."
    ),
    prop!(
        "node_types",
        "NodeTypes<N, E>",
        "built-ins",
        "Node views by kind: input, default, output, group and yours."
    ),
    prop!(
        "edge_types",
        "EdgeTypes<N, E>",
        "built-ins",
        "Edge views and path functions by kind."
    ),
    prop!(
        "fit_view",
        "bool",
        "false",
        "Fits all nodes into view once they are measured."
    ),
    prop!("viewport", "Viewport", "—", "The initial pan and zoom."),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the pane's own. Override --zf-* tokens here."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "Overlays: Background, Controls, MiniMap and Panel."
    ),
];

const HANDLE_PROPS: &[PropDoc] = &[
    prop!(
        "add_node / add_edge",
        "Node<N> / Edge<E>",
        "—",
        "Adds a node or edge as one undo step."
    ),
    prop!(
        "delete / delete_selected",
        "&[NodeId], &[EdgeId]",
        "—",
        "Removes elements and their connected edges."
    ),
    prop!(
        "update_node_data",
        "&NodeId, FnOnce(&mut N)",
        "—",
        "Updates a node's data."
    ),
    prop!(
        "layout(algorithm)",
        "impl Layout",
        "—",
        "Runs Layered, Tree, Force, Grid or Compound layout on a worker thread."
    ),
    prop!(
        "undo / redo",
        "bool",
        "—",
        "Steps through the history. See also can_undo and can_redo."
    ),
    prop!(
        "fit_nodes / center_on_node",
        "&[NodeId]",
        "—",
        "Animates the viewport to the given nodes."
    ),
    prop!(
        "snapshot / restore",
        "Snapshot<N, E>",
        "—",
        "Saves or restores the graph and viewport."
    ),
    prop!(
        "with_graph(|g| …)",
        "R",
        "—",
        "Reads the graph."
    ),
    prop!(
        "view()",
        "FlowView",
        "—",
        "The viewport, for a FlowDragSource outside the flow."
    ),
];

const CONFIG_PROPS: &[PropDoc] = &[
    prop!(
        "zoom.scroll_modifier",
        "Option<Modifiers>",
        "None",
        "Modifier required to zoom with the wheel. Some(CONTROL) lets the page scroll."
    ),
    prop!(
        "pan.on_scroll",
        "bool",
        "false",
        "Whether the wheel pans instead of zooming."
    ),
    prop!(
        "snap",
        "SnapConfig",
        "off",
        "A grid and alignment guides while dragging."
    ),
    prop!(
        "connect",
        "ConnectConfig",
        "loose",
        "Strict or loose handles, connection radius and the drag line."
    ),
    prop!(
        "edges",
        "EdgeDefaults",
        "bezier",
        "Kind and markers for new edges."
    ),
    prop!(
        "nodes",
        "NodeDefaults",
        "editable",
        "Draggable, selectable, connectable and deletable by default."
    ),
    prop!(
        "keys",
        "KeyMap",
        "default",
        "Keyboard bindings."
    ),
    prop!(
        "motion",
        "MotionConfig",
        "on",
        "Animation of fits, layouts and undo. Respects reduced motion."
    ),
    prop!(
        "render",
        "RenderConfig",
        "default",
        "Culling, low-detail zoom level and edge batching."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Delete", "Backspace"],
        action: "Deletes the selected nodes and edges.",
    },
    KeyDoc {
        keys: &["Ctrl+A"],
        action: "Selects everything.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undo and redo.",
    },
    KeyDoc {
        keys: &["←", "→", "↑", "↓"],
        action: "Moves the selection, or pans when nothing is selected.",
    },
    KeyDoc {
        keys: &["Shift+drag"],
        action: "Draws a selection box.",
    },
    KeyDoc {
        keys: &["Ctrl+Wheel"],
        action: "Zooms around the pointer.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Cancels a connection or clears the selection.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "zgui-flow",
            lead = "Node graphs with custom nodes, edge types, automatic layout, undo and a minimap.",
            trail = vec!["Ecosystem"],
            crates = vec!["zgui-flow", "zgui-flow-core", "zgui-flow-layout"]
        ) {
            Example(
                files = sources!["examples/basic.rs", "examples/flow.css"],
                height = "460px",
                padded = false,
                center = false
            ) {
                FlowBasic()
            }
            Callout(kind = CalloutKind::Tip, title = "Zooming") {
                Prose(text = "Hold **Ctrl** and scroll to zoom. Drag the pane to pan.")
            }
            Section(title = "Installation") {
                CodeBlock(code = INSTALL, lang = Lang::Toml, title = "Cargo.toml")
            }
            Section(title = "Usage") {
                Prose(text = "A flow fills its parent, so the parent needs a size. Pass a `graph`, \
                              or a `FlowHandle` to control the flow from outside.")
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Custom nodes",
                    description = "Nodes with typed data and zgui-ui controls, wrapped in `NoDrag`.",
                    files = sources!["examples/custom_nodes.rs", "examples/custom_nodes.css"],
                    height = "460px",
                    padded = false,
                    center = false
                ) {
                    FlowCustomNodes()
                }
                Example(
                    title = "Edge types",
                    description = "Bezier, simple bezier, straight, step and smooth step edges, with \
                                   markers, labels and an animated edge. The orthogonal edge routes \
                                   around the draggable obstacle.",
                    files = sources!["examples/edge_types.rs", "examples/flow.css"],
                    height = "460px",
                    padded = false,
                    center = false
                ) {
                    FlowEdgeTypes()
                }
                Example(
                    title = "Automatic layout",
                    description = "Layered, tree, force and grid layouts, computed on a worker thread.",
                    files = sources!["examples/auto_layout.rs", "examples/auto_layout.css"],
                    height = "460px",
                    padded = false,
                    center = false
                ) {
                    FlowAutoLayout()
                }
                Example(
                    title = "Workflow builder",
                    description = "Drag steps from the palette (each a `FlowDragSource`) onto the pane. \
                                   **Tidy up** re-runs the layout.",
                    files = sources!["examples/workflow.rs", "examples/workflow.css"],
                    height = "520px",
                    padded = false,
                    center = false
                ) {
                    FlowWorkflow()
                }
            }
            Section(title = "Theming") {
                Prose(text = "The flow reads `--zf-*` tokens, which default to zgui-ui tokens. \
                              Override them on the flow's class or an ancestor. Interaction states \
                              are `data-*` attributes.")
                CodeBlock(code = THEME_CSS, lang = Lang::Css, title = "flow.css")
            }
            Section(title = "API reference") {
                PropsTable(props = FLOW_PROPS, caption = "Flow")
                PropsTable(props = CONFIG_PROPS, caption = "FlowConfig")
                PropsTable(props = HANDLE_PROPS, caption = "FlowHandle")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
        }
    }
}

const INSTALL: &str = r#"[dependencies]
zgui = "0.1"
zgui-ui = "0.1"
# layout (Layered, Tree, Force, Grid) is a default feature
zgui-flow = { git = "https://github.com/zortax/zgui-flow" }"#;

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_flow::prelude::*;

let graph: Graph = Graph::new()
    .with_node(Node::new("a", (0.0, 0.0)).kind(NodeKind::input()).label("Input"))
    .with_node(Node::new("b", (0.0, 120.0)).label("Output"))
    .with_edge(Edge::new("a-b", "a", "b").animated(true));

let mut config = FlowConfig::default();
config.zoom.scroll_modifier = Some(Modifiers::CONTROL);

view! {
    Flow(graph = graph, config = config, fit_view = true, class = "canvas") {
        Background()
        Controls()
        MiniMap()
    }
}"#;

const THEME_CSS: &str = r#".canvas {
    --zf-node-radius: var(--zui-radius-xl);
    --zf-node-border-selected: var(--zui-color-primary);
    --zf-edge-stroke: var(--zui-color-muted-foreground);
    --zf-edge-stroke-selected: var(--zui-color-primary);
    --zf-pattern: color-mix(in oklab, var(--zui-color-primary) 25%, transparent);
}

/* Every state is an attribute. */
.canvas .zf-node[data-selected] .card {
    box-shadow: 0 0 0 2px var(--zf-node-ring-selected);
}"#;
