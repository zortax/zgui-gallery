use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn HolesAndSnapshots() -> impl IntoView {
    install_stylesheet("example-reactivity-holes", include_str!("holes.css"));
    let count = RwSignal::new(0);

    view! {
        column(class = "holes") {
            Button(on:click = move |_| count.update(|n| *n += 1)) {"Add one"}
            row(class = "holes__grid") {
                column(class = "holes__cell") {
                    text(class = "holes__code") {"text {{count.get()}}"}
                    // Read while the view is built: a plain value, written once.
                    text(class = "holes__value") {{count.get().to_string()}}
                    text(class = "holes__note") {"A snapshot. It never changes."}
                }
                column(class = "holes__cell", class:even = move || count.get() % 2 == 0) {
                    text(class = "holes__code") {"text {{move || count.get()}}"}
                    // A closure: a reactive hole that re-runs when `count` changes.
                    text(class = "holes__value") {{move || count.get().to_string()}}
                    text(class = "holes__note") {
                        {move || if count.get() % 2 == 0 { "Even, so class:even is on." }
                            else { "Odd, so class:even is off." }}
                    }
                }
            }
        }
    }
}
