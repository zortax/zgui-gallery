use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ConditionalBranch() -> impl IntoView {
    install_stylesheet(
        "example-reactivity-conditional",
        include_str!("conditional.css"),
    );
    let open = RwSignal::new_local(true);
    let toggle = NodeRef::new();

    view! {
        column(class = "conditional") {
            row(class = "conditional__toggle") {
                Switch(checked = open, node_ref = toggle)
                Label(control = toggle) {"Show the panel"}
            }
            // The condition is a closure. Only a change of its answer swaps the branch.
            if move || open.get() {
                Panel()
            } else {
                text(class = "conditional__empty") {
                    "Hidden. The branch, its nodes and its signals no longer exist."
                }
            }
        }
    }
}

/// State created in a branch lives exactly as long as the branch is shown.
#[component]
fn Panel() -> impl IntoView {
    let clicks = RwSignal::new(0);

    view! {
        row(class = "conditional__panel") {
            column(class = "conditional__text") {
                text(class = "conditional__title") {
                    {move || format!("Clicked {} times", clicks.get())}
                }
                text(class = "conditional__hint") {
                    "Hide and show the panel: the count starts over."
                }
            }
            Button(
                variant = ButtonVariant::Outline,
                on:click = move |_| clicks.update(|n| *n += 1)
            ) {
                "Click"
            }
        }
    }
}
