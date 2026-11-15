use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The context key is the type, so wrap the value in a type of its own. A signal inside makes the
/// context drive the interface: a context lookup itself is not reactive.
#[derive(Copy, Clone)]
struct Accent(RwSignal<&'static str>);

const HUES: &[&str] = &[
    "var(--zui-color-info)",
    "var(--zui-color-success)",
    "var(--zui-color-destructive)",
];

#[component]
pub fn ContextAccent() -> impl IntoView {
    install_stylesheet("example-reactivity-context", include_str!("context.css"));
    let accent = RwSignal::new(HUES[0]);
    provide_context(Accent(accent));

    view! {
        column(class = "context") {
            row(class = "doc-row") {
                {HUES
                    .iter()
                    .map(|hue| view! {
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Sm,
                            on:click = move |_| accent.set(hue)
                        ) {
                            box(class = "context__dot", style:background-color = *hue)
                            "Use"
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
            row(class = "context__panels") {
                // Neither panel takes the accent as a prop: the leaves read it from context.
                Panel(title = "Outer provider")
                Shadowing()
            }
        }
    }
}

/// A nested provider of the same type shadows the outer one for its subtree only.
#[component]
fn Shadowing() -> impl IntoView {
    provide_context(Accent(RwSignal::new("var(--zui-color-warning)")));
    view! { Panel(title = "Nested provider") }
}

#[component]
fn Panel(#[prop(into)] title: String) -> impl IntoView {
    view! {
        column(class = "context__panel") {
            text(class = "context__title") {{title}}
            row(class = "context__leaves") {
                Leaf()
                Leaf()
                Leaf()
            }
        }
    }
}

/// Deep in the tree, a leaf looks the accent up once, in its body.
#[component]
fn Leaf() -> impl IntoView {
    let Accent(accent) = expect_context::<Accent>();
    view! {
        box(class = "context__leaf", style:background-color = move || Some(accent.get().to_owned()))
    }
}
