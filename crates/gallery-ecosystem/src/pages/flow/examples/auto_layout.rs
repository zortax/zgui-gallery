use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_flow::prelude::*;
use zgui_ui::prelude::*;

const CSS: &str = include_str!("auto_layout.css");

/// The modules of an application and what uses what.
fn graph() -> Graph {
    let modules = [
        "app", "ui", "net", "store", "widgets", "theme", "http", "cache", "db", "layout", "text",
        "tls", "sql", "core",
    ];
    let uses = [
        ("app", "ui"),
        ("app", "net"),
        ("app", "store"),
        ("ui", "widgets"),
        ("ui", "theme"),
        ("net", "http"),
        ("net", "cache"),
        ("store", "cache"),
        ("store", "db"),
        ("widgets", "layout"),
        ("widgets", "text"),
        ("theme", "text"),
        ("http", "tls"),
        ("db", "sql"),
        ("layout", "core"),
        ("text", "core"),
        ("tls", "core"),
        ("sql", "core"),
    ];
    let mut graph = Graph::new();
    for (i, id) in modules.iter().enumerate() {
        let at = ((i % 5) as f64 * 40.0, (i / 5) as f64 * 30.0);
        graph
            .insert_node(Node::new(*id, at).label(*id))
            .expect("ids are unique");
    }
    for (from, to) in uses {
        let edge = Edge::new(format!("{from}-{to}"), from, to)
            .marker_end(Marker::new(MarkerKind::ArrowClosed));
        graph.insert_edge(edge).expect("both ends exist");
    }
    graph
}

/// Moves every node somewhere else, so the next layout has work to do.
fn scatter(flow: FlowHandle<(), ()>) {
    let targets = flow.with_graph(|g| {
        g.nodes()
            .enumerate()
            .map(|(i, node)| {
                let seed = (i as f64 * 12.9898).sin() * 43_758.545;
                NodeTarget {
                    id: node.id.clone(),
                    position: Point::new(
                        seed.fract().abs() * 800.0,
                        (seed * 1.7).fract().abs() * 500.0,
                    ),
                    size: None,
                }
            })
            .collect()
    });
    flow.animate_nodes(targets);
}

#[component]
pub fn FlowAutoLayout() -> impl IntoView {
    install_stylesheet("example-flow-auto-layout", CSS);
    let mut config = FlowConfig::default();
    config.zoom.scroll_modifier = Some(Modifiers::CONTROL);
    // A handle made before the flow, so the panel can drive it.
    let flow = FlowHandle::with_config(graph(), config);
    flow.set_events(FlowEvents::new().on_init(move |()| {
        flow.layout(Layered::new());
    }));
    let algorithm = RwSignal::new_local(vec!["layered".to_owned()]);
    let horizontal = RwSignal::new_local(false);

    // Every layout runs on a worker; the nodes glide to the result, and one undo puts them back.
    let arrange_as = move |name: Option<&str>, sideways: bool| {
        let direction = if sideways {
            Direction::LeftRight
        } else {
            Direction::TopBottom
        };
        match name {
            Some("tree") => flow.layout(Tree::new().direction(direction)),
            Some("force") => flow.layout(Force::new()),
            Some("grid") => flow.layout(Grid::new()),
            _ => flow.layout(Layered::new().direction(direction)),
        }
    };
    let arrange = move || {
        arrange_as(
            algorithm.get_untracked().first().map(String::as_str),
            horizontal.get_untracked(),
        );
    };
    let algorithm_choice = Binding::controlled(algorithm, move |picked: Vec<String>| {
        if !picked.is_empty() {
            arrange_as(
                picked.first().map(String::as_str),
                horizontal.get_untracked(),
            );
            algorithm.set(picked);
        }
    });
    let on_direction = UnsyncCallback::new(move |sideways: bool| {
        arrange_as(
            algorithm.get_untracked().first().map(String::as_str),
            sideways,
        );
    });
    let no_undo = Signal::derive_local(move || !flow.can_undo());
    let no_redo = Signal::derive_local(move || !flow.can_redo());

    view! {
        Flow(handle = flow, fit_view = true, class = "flow-layout") {
            Background()
            Controls()
            Panel(position = PanelPosition::BottomRight) {
                column(class = "flow-layout__panel") {
                    ToggleGroup(
                        value = algorithm_choice,
                        size = ToggleSize::Sm,
                        variant = ToggleVariant::Outline,
                        label = "Algorithm"
                    ) {
                        ToggleGroupItem(value = "layered") {"Layered"}
                        ToggleGroupItem(value = "tree") {"Tree"}
                        ToggleGroupItem(value = "force") {"Force"}
                        ToggleGroupItem(value = "grid") {"Grid"}
                    }
                    row(class = "flow-layout__row") {
                        Switch(
                            checked = horizontal,
                            on_change = on_direction,
                            size = SwitchSize::Sm
                        )
                        text {"Left to right"}
                    }
                    row(class = "flow-layout__row") {
                        Button(size = ButtonSize::Sm, on:click = move |_| arrange()) {
                            Lucide(icon = lucide::WORKFLOW)
                            "Lay out"
                        }
                        Button(
                            size = ButtonSize::Sm,
                            variant = ButtonVariant::Outline,
                            on:click = move |_| scatter(flow)
                        ) {
                            Lucide(icon = lucide::SHUFFLE)
                            "Scatter"
                        }
                        Button(
                            size = ButtonSize::IconSm,
                            variant = ButtonVariant::Ghost,
                            disabled = no_undo,
                            a11y:label = "Undo",
                            on:click = move |_| { flow.undo(); }
                        ) {
                            Lucide(icon = lucide::UNDO_2)
                        }
                        Button(
                            size = ButtonSize::IconSm,
                            variant = ButtonVariant::Ghost,
                            disabled = no_redo,
                            a11y:label = "Redo",
                            on:click = move |_| { flow.redo(); }
                        ) {
                            Lucide(icon = lucide::REDO_2)
                        }
                    }
                }
            }
        }
    }
}
