use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ButtonDemo() -> impl IntoView {
    let count = RwSignal::new_local(0);

    view! {
        row(class = "doc-row") {
            Button(on:click = move |_| count.update(|n| *n += 1)) {
                Lucide(icon = lucide::PLUS)
                "Add one"
            }
            Button(variant = ButtonVariant::Outline, on:click = move |_| count.set(0)) {"Reset"}
            text {{move || format!("Pressed {} times", count.get())}}
        }
    }
}
