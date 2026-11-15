use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FocusOrder() -> impl IntoView {
    install_stylesheet("example-a11y-focus-order", include_str!("focus_order.css"));
    let skip_middle = RwSignal::new_local(false);
    let last = NodeRef::new();
    let group = NodeRef::new();
    // Which node holds focus, as a signal; `contains` asks whether it is inside the group.
    let focused = focused_node();
    let inside = move || focused.get().is_some_and(|node| group.contains(node));

    view! {
        column(class = "order") {
            row(class = "order__controls") {
                Switch(checked = skip_middle, a11y:label = "Skip the middle card")
                text {"Take the middle card out of the Tab order"}
            }
            row(class = "order__cards", node_ref = group) {
                // A box is not focusable; `tabindex` makes it so. `Sequential` is reached by Tab
                // in document order, `Programmatic` only from code or a press.
                box(class = "order__card", tabindex = Focus::Sequential) {"First"}
                box(
                    class = "order__card",
                    class:skipped = skip_middle,
                    tabindex = move || {
                        if skip_middle.get() { Focus::Programmatic } else { Focus::Sequential }
                    }
                ) {"Second"}
                box(class = "order__card", tabindex = Focus::Sequential, node_ref = last) {"Third"}
            }
            row(class = "order__controls") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| last.focus()
                ) {"Focus the third card"}
                text(class = "order__status") {
                    {move || if inside() { "Focus is in the cards" } else { "Focus is elsewhere" }}
                }
            }
        }
    }
}
