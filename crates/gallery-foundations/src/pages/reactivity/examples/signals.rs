use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SignalBasics() -> impl IntoView {
    // `signal` returns a reader and a writer; `RwSignal::new` is the same state in one handle.
    let (count, set_count) = signal(0);
    let step = RwSignal::new(1);

    // A derived value is a plain closure. Called inside a hole, its reads are tracked there.
    let doubled = move || count.get() * 2;

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Button(on:click = move |_| set_count.update(|n| *n += step.get())) {
                    {move || format!("Add {}", step.get())}
                }
                Button(
                    variant = ButtonVariant::Outline,
                    on:click = move |_| step.update(|s| *s = if *s == 1 { 10 } else { 1 })
                ) {"Change step"}
                Button(variant = ButtonVariant::Ghost, on:click = move |_| set_count.set(0)) {
                    "Reset"
                }
            }
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Secondary) {
                    {move || format!("count = {}", count.get())}
                }
                Badge(variant = BadgeVariant::Outline) {
                    {move || format!("doubled = {}", doubled())}
                }
            }
        }
    }
}
