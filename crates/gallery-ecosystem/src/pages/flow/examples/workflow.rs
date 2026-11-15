use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_flow::prelude::*;
use zgui_ui::prelude::*;

const CSS: &str = include_str!("workflow.css");

/// What a step does. Each kind has an icon, a category and its own handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepKind {
    Webhook,
    Http,
    Condition,
    Email,
    Delay,
}

impl StepKind {
    const ALL: [StepKind; 5] = [
        StepKind::Webhook,
        StepKind::Http,
        StepKind::Condition,
        StepKind::Email,
        StepKind::Delay,
    ];

    fn name(self) -> &'static str {
        match self {
            StepKind::Webhook => "Webhook",
            StepKind::Http => "HTTP request",
            StepKind::Condition => "Condition",
            StepKind::Email => "Send email",
            StepKind::Delay => "Delay",
        }
    }

    fn category(self) -> &'static str {
        match self {
            StepKind::Webhook => "trigger",
            StepKind::Condition => "logic",
            StepKind::Delay => "time",
            StepKind::Http | StepKind::Email => "action",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            StepKind::Webhook => lucide::WEBHOOK,
            StepKind::Http => lucide::GLOBE,
            StepKind::Condition => lucide::SPLIT,
            StepKind::Email => lucide::MAIL,
            StepKind::Delay => lucide::CLOCK,
        }
    }
}

/// The data of a step node.
#[derive(Clone, Debug, PartialEq)]
struct Step {
    kind: StepKind,
    title: String,
    detail: String,
}

impl Default for Step {
    fn default() -> Self {
        Self {
            kind: StepKind::Http,
            title: String::new(),
            detail: String::new(),
        }
    }
}

#[component]
fn StepNode(props: NodeProps<Step, ()>) -> impl IntoView {
    let step = props.data().unwrap_or_default();
    let kind = step.kind;
    let target = (kind != StepKind::Webhook)
        .then(|| view! { Handle(kind = HandleKind::Target, side = Side::Top) }.into_view());
    let sources = if kind == StepKind::Condition {
        AnyView::new(view! {
            Handle(
                kind = HandleKind::Source,
                side = Side::Bottom,
                id = "yes",
                class = "step__port--yes"
            )
            Handle(
                kind = HandleKind::Source,
                side = Side::Bottom,
                id = "no",
                class = "step__port--no"
            )
            row(class = "step__branches") {
                text(class = "step__branch step__branch--yes") {"yes"}
                text(class = "step__branch step__branch--no") {"no"}
            }
        })
    } else {
        AnyView::new(view! { Handle(kind = HandleKind::Source, side = Side::Bottom) })
    };
    view! {
        column(class = "step", attr:data-category = kind.category()) {
            row(class = "step__header") {
                box(class = "step__mark") { Lucide(icon = kind.icon()) }
                column(class = "step__titles") {
                    text(class = "step__kind") {{kind.name()}}
                    text(class = "step__title") {{step.title}}
                }
            }
            text(class = "step__detail") {{step.detail}}
            {target}
            {sources}
        }
    }
}

fn step(id: &str, kind: StepKind, title: &str, detail: &str) -> Node<Step> {
    let data = Step {
        kind,
        title: title.to_owned(),
        detail: detail.to_owned(),
    };
    Node::with_data(id, (0.0, 0.0), data).kind("step")
}

fn graph() -> Graph<Step, ()> {
    Graph::new()
        .with_node(step(
            "hook",
            StepKind::Webhook,
            "Order placed",
            "POST /hooks/orders",
        ))
        .with_node(step(
            "fetch",
            StepKind::Http,
            "Fetch order",
            "GET /api/orders/:id",
        ))
        .with_node(step(
            "paid",
            StepKind::Condition,
            "Paid?",
            "order.status == \"paid\"",
        ))
        .with_node(step(
            "receipt",
            StepKind::Email,
            "Send receipt",
            "to customer.email",
        ))
        .with_node(step("wait", StepKind::Delay, "Wait a day", "24 hours"))
        .with_node(step(
            "remind",
            StepKind::Email,
            "Payment reminder",
            "to customer.email",
        ))
        .with_edge(Edge::new("e1", "hook", "fetch"))
        .with_edge(Edge::new("e2", "fetch", "paid"))
        .with_edge(Edge::new("e3", "paid", "receipt").source_handle("yes"))
        .with_edge(Edge::new("e4", "paid", "wait").source_handle("no"))
        .with_edge(Edge::new("e5", "wait", "remind").animated(true))
}

/// The steps a person drags onto the flow.
#[component]
fn Palette(flow: FlowHandle<Step, ()>) -> impl IntoView {
    let count = RwSignal::new_local(0u32);
    let items: Vec<_> = StepKind::ALL
        .iter()
        .map(|&kind| {
            // A drop on the pane adds a step there, centred on the pointer.
            let on_drop = UnsyncCallback::new(move |at: Point| {
                count.update(|n| *n += 1);
                let id = format!("new-{}", count.get_untracked());
                let mut node = step(&id, kind, kind.name(), "Drag a handle to connect");
                node.position = at - Size::new(220.0, 84.0).to_vec2() / 2.0;
                flow.add_node(node);
            });
            view! {
                FlowDragSource(view = flow.view(), on_drop = on_drop, class = "palette-item") {
                    box(class = "step__mark", attr:data-category = kind.category()) {
                        Lucide(icon = kind.icon())
                    }
                    text {{kind.name()}}
                }
            }
            .into_view()
        })
        .collect();
    view! {
        column(class = "workflow__palette") {
            text(class = "workflow__heading") {"Steps"}
            text(class = "workflow__hint") {"Drag a step onto the canvas."}
            {items}
        }
    }
}

#[component]
pub fn FlowWorkflow() -> impl IntoView {
    install_stylesheet("example-flow-workflow", CSS);
    let mut config = FlowConfig::default();
    config.zoom.scroll_modifier = Some(Modifiers::CONTROL);
    config.edges.kind = EdgeKind::smooth_step();
    config.edges.markers.end = Some(Marker::new(MarkerKind::ArrowClosed));
    config.render.estimated_node_size = Size::new(220.0, 84.0);
    let flow = FlowHandle::with_config(graph(), config);
    let tidy = move || flow.layout(Layered::new().direction(Direction::TopBottom));
    flow.set_events(FlowEvents::new().on_init(move |()| tidy()));
    let types = NodeTypes::new().with("step", |props| view! { StepNode(props = props) });

    view! {
        row(class = "workflow") {
            Palette(flow = flow)
            Flow(handle = flow, node_types = types, class = "workflow__flow") {
                Background(gap = 24.0)
                Controls(show_history = true)
                Panel(position = PanelPosition::TopRight) {
                    Button(
                        size = ButtonSize::Sm,
                        variant = ButtonVariant::Outline,
                        on:click = move |_| tidy()
                    ) {
                        Lucide(icon = lucide::WORKFLOW)
                        "Tidy up"
                    }
                }
            }
        }
    }
}
