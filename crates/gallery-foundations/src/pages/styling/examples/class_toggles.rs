use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ClassToggles() -> impl IntoView {
    install_stylesheet(
        "example-styling-class-toggles",
        include_str!("class_toggles.css"),
    );
    let done = RwSignal::new_local(false);
    let pinned = RwSignal::new_local(true);
    let urgent = RwSignal::new_local(false);

    view! {
        column(class = "toggles") {
            row(class = "doc-row") {
                Toggle(pressed = done, variant = ToggleVariant::Outline, size = ToggleSize::Sm) {
                    Lucide(icon = lucide::CIRCLE_CHECK)
                    "done"
                }
                Toggle(pressed = pinned, variant = ToggleVariant::Outline, size = ToggleSize::Sm) {
                    Lucide(icon = lucide::PIN)
                    "pinned"
                }
                Toggle(pressed = urgent, variant = ToggleVariant::Outline, size = ToggleSize::Sm) {
                    Lucide(icon = lucide::FLAME)
                    "urgent"
                }
            }
            // `class` is fixed; each `class:name` adds or removes one class and leaves the
            // rest of the list alone. A signal works directly, a closure for anything computed.
            row(
                class = "task",
                class:done = done,
                class:pinned = pinned,
                class:urgent = move || urgent.get() && !done.get()
            ) {
                Lucide(icon = lucide::PIN, class = "task__pin")
                column(class = "task__text") {
                    text(class = "task__title") {"Ship the gallery"}
                    text(class = "task__meta") {
                        {move || match (done.get(), urgent.get()) {
                            (true, _) => "Finished",
                            (false, true) => "Due today",
                            (false, false) => "Due Friday",
                        }}
                    }
                }
                Lucide(icon = lucide::FLAME, class = "task__flame")
            }
        }
    }
}
