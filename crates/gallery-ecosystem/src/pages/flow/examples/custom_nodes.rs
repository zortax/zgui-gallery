use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_flow::prelude::*;
use zgui_ui::prelude::*;

const CSS: &str = include_str!("custom_nodes.css");

/// The data of every node kind in this flow.
#[derive(Clone, Debug, Default, PartialEq)]
enum Mixer {
    #[default]
    Empty,
    Colour {
        hue: f64,
    },
    Blend {
        mode: String,
    },
    Enabled {
        on: bool,
    },
}

type Props = NodeProps<Mixer, ()>;

/// A colour a program would compute: content, so it is not a theme token.
fn swatch(hue: f64) -> String {
    format!("oklch(0.72 0.15 {hue:.0})")
}

#[component]
fn ColourNode(props: Props) -> impl IntoView {
    let read = props.clone();
    let hue = Signal::derive_local(move || match read.data() {
        Some(Mixer::Colour { hue }) => hue,
        _ => 0.0,
    });
    let write =
        UnsyncCallback::new(move |hue: f64| props.update_data(|d| *d = Mixer::Colour { hue }));
    view! {
        column(class = "mixer-node") {
            row(class = "mixer-node__head") {
                box(
                    class = "mixer-node__chip",
                    style:background-color = move || Some(swatch(hue.get()))
                ) {}
                text(class = "mixer-node__title") {"Colour"}
                spacer()
                text(class = "mixer-node__meta") {{move || format!("{:.0}°", hue.get())}}
            }
            NoDrag {
                Slider(
                    value = {Binding::Controlled { read: hue, write }},
                    min = 0.0,
                    max = 360.0,
                    label = "Hue"
                )
            }
            Handle(kind = HandleKind::Source, side = Side::Right, id = "out")
        }
    }
}

#[component]
fn BlendNode(props: Props) -> impl IntoView {
    let read = props.clone();
    let mode = Signal::derive_local(move || match read.data() {
        Some(Mixer::Blend { mode }) => mode,
        _ => "average".to_owned(),
    });
    let write =
        UnsyncCallback::new(move |mode: String| props.update_data(|d| *d = Mixer::Blend { mode }));
    view! {
        column(class = "mixer-node mixer-node--blend") {
            text(class = "mixer-node__title") {"Blend"}
            NoDrag {
                Select(value = {Binding::Controlled { read: mode, write }}) {
                    SelectTrigger(
                        size = SelectTriggerSize::Sm,
                        label = "Blend mode"
                    ) { SelectValue() }
                    SelectContent {
                        SelectItem(value = "average") {"Average"}
                        SelectItem(value = "first") {"First only"}
                        SelectItem(value = "complement") {"Complement"}
                    }
                }
            }
            Handle(kind = HandleKind::Target, side = Side::Left, id = "a", style:top = "35%")
            Handle(kind = HandleKind::Target, side = Side::Left, id = "b", style:top = "75%")
            Handle(kind = HandleKind::Source, side = Side::Right, id = "out")
        }
    }
}

#[component]
fn EnabledNode(props: Props) -> impl IntoView {
    let read = props.clone();
    let on = Signal::derive_local(move || matches!(read.data(), Some(Mixer::Enabled { on: true })));
    let write =
        UnsyncCallback::new(move |on: bool| props.update_data(|d| *d = Mixer::Enabled { on }));
    view! {
        column(class = "mixer-node") {
            text(class = "mixer-node__title") {"Output"}
            NoDrag {
                row(class = "mixer-node__row") {
                    Switch(
                        checked = {Binding::Controlled { read: on, write }},
                        size = SwitchSize::Sm
                    )
                    text(class = "mixer-node__meta") {
                        {move || if on.get() { "enabled" } else { "muted" }}
                    }
                }
            }
            Handle(kind = HandleKind::Source, side = Side::Right, id = "out")
        }
    }
}

/// The hues and switches upstream of `id`, with each blend applied on the way.
fn evaluate(flow: FlowHandle<Mixer, ()>, id: &zgui_flow::core::id::NodeId) -> (Option<f64>, bool) {
    let sources: Vec<_> = flow.with_graph(|g| {
        g.incoming(id)
            .iter()
            .filter_map(|e| g.edge(e).map(|e| e.source.clone()))
            .collect()
    });
    let mut hues = Vec::new();
    let mut enabled = true;
    for source in sources {
        match flow.node_data(&source) {
            Some(Mixer::Colour { hue }) => hues.push(hue),
            Some(Mixer::Enabled { on }) => enabled &= on,
            Some(Mixer::Blend { mode }) => {
                if let (Some(hue), on) = blend(flow, &source, &mode) {
                    hues.push(hue);
                    enabled &= on;
                }
            }
            _ => {}
        }
    }
    (circular_mean(&hues), enabled)
}

/// What a blend node puts out.
fn blend(
    flow: FlowHandle<Mixer, ()>,
    id: &zgui_flow::core::id::NodeId,
    mode: &str,
) -> (Option<f64>, bool) {
    let (mean, on) = evaluate(flow, id);
    let first = flow.with_graph(|g| {
        g.incoming(id)
            .iter()
            .filter_map(|e| g.edge(e))
            .find(|e| e.target_handle.as_ref().is_some_and(|h| h.as_str() == "a"))
            .and_then(|e| match flow.node_data(&e.source) {
                Some(Mixer::Colour { hue }) => Some(hue),
                _ => None,
            })
    });
    let hue = match mode {
        "first" => first.or(mean),
        "complement" => mean.map(|h| (h + 180.0) % 360.0),
        _ => mean,
    };
    (hue, on)
}

/// The average of angles, taken around the circle.
fn circular_mean(hues: &[f64]) -> Option<f64> {
    if hues.is_empty() {
        return None;
    }
    let (sin, cos) = hues.iter().fold((0.0, 0.0), |(s, c), h| {
        let r = h.to_radians();
        (s + r.sin(), c + r.cos())
    });
    Some(sin.atan2(cos).to_degrees().rem_euclid(360.0))
}

#[component]
fn PreviewNode(props: Props) -> impl IntoView {
    let flow = props.flow;
    let id = props.id.clone();
    let result = Signal::derive_local(move || {
        flow.edge_ids();
        evaluate(flow, &id)
    });
    let fill = move || match result.get() {
        (Some(hue), true) => Some(swatch(hue)),
        _ => Some("transparent".to_owned()),
    };
    view! {
        column(class = "mixer-node mixer-node--preview") {
            text(class = "mixer-node__title") {"Preview"}
            box(class = "mixer-node__preview", style:background-color = fill) {}
            text(class = "mixer-node__meta") {{move || match result.get() {
                (Some(hue), true) => format!("oklch(0.72 0.15 {hue:.0})"),
                (Some(_), false) => "muted".to_owned(),
                (None, _) => "no input".to_owned(),
            }}}
            Handle(kind = HandleKind::Target, side = Side::Left)
        }
    }
}

fn graph() -> Graph<Mixer, ()> {
    let colour = |id: &str, y: f64, hue: f64| {
        Node::with_data(id, (0.0, y), Mixer::Colour { hue }).kind("colour")
    };
    Graph::new()
        .with_node(colour("coral", 0.0, 25.0))
        .with_node(colour("sky", 130.0, 230.0))
        .with_node(
            Node::with_data(
                "blend",
                (300.0, 50.0),
                Mixer::Blend {
                    mode: "average".into(),
                },
            )
            .kind("blend"),
        )
        .with_node(
            Node::with_data("switch", (300.0, 230.0), Mixer::Enabled { on: true }).kind("enabled"),
        )
        .with_node(Node::with_data("preview", (580.0, 90.0), Mixer::Empty).kind("preview"))
        .with_edge(
            Edge::new("e1", "coral", "blend")
                .source_handle("out")
                .target_handle("a"),
        )
        .with_edge(
            Edge::new("e2", "sky", "blend")
                .source_handle("out")
                .target_handle("b"),
        )
        .with_edge(
            Edge::new("e3", "blend", "preview")
                .source_handle("out")
                .animated(true),
        )
        .with_edge(
            Edge::new("e4", "switch", "preview")
                .source_handle("out")
                .kind(EdgeKind::smooth_step()),
        )
}

#[component]
pub fn FlowCustomNodes() -> impl IntoView {
    install_stylesheet("example-flow-custom-nodes", CSS);
    let mut config = FlowConfig::default();
    config.zoom.scroll_modifier = Some(Modifiers::CONTROL);
    let types = NodeTypes::new()
        .with("colour", |props| view! { ColourNode(props = props) })
        .with("blend", |props| view! { BlendNode(props = props) })
        .with("enabled", |props| view! { EnabledNode(props = props) })
        .with("preview", |props| view! { PreviewNode(props = props) });

    view! {
        Flow(
            graph = graph(),
            config = config,
            node_types = types,
            fit_view = true,
            class = "flow-mixer"
        ) {
            Background(variant = BackgroundVariant::Dots, gap = 18.0)
            Controls()
        }
    }
}
