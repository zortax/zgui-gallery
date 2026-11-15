use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("list.css");

const SAMPLE: [&str; 3] = [
    "Draft the Q4 roadmap",
    "Review Mei's pull request",
    "Book the offsite",
];

#[component]
pub fn EmptyList() -> impl IntoView {
    install_stylesheet("example-empty-list", CSS);
    let tasks = RwSignal::new_local(SAMPLE.map(str::to_owned).to_vec());
    let restore = move |_: &mut EventCx<'_, events::Click>| {
        tasks.set(SAMPLE.map(str::to_owned).to_vec());
    };

    view! {
        column(class = "task-panel") {
            row(class = "task-panel__header") {
                text(class = "task-panel__title") {"Today"}
                Badge(variant = BadgeVariant::Secondary) {
                    {move || tasks.with(Vec::len).to_string()}
                }
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    disabled = Signal::derive_local(move || tasks.with(Vec::is_empty)),
                    on:click = move |_| tasks.set(Vec::new())
                ) {
                    "Complete all"
                }
            }
            if move || tasks.with(Vec::is_empty) {
                Empty {
                    EmptyHeader {
                        EmptyMedia(variant = EmptyMediaVariant::Icon) {
                            Lucide(icon = lucide::LIST_CHECKS)
                        }
                        EmptyTitle {"All done for today"}
                        EmptyDescription {"Nothing left on your list. Enjoy the quiet."}
                    }
                    EmptyContent {
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Sm,
                            on:click = restore
                        ) {
                            Lucide(icon = lucide::ROTATE_CCW)
                            "Bring the tasks back"
                        }
                    }
                }
            } else {
                column(class = "task-panel__list") {
                    for task in move || tasks.get(), key = |task: &String| task.clone() {
                        row(class = "task-panel__task") {
                            Lucide(icon = lucide::CIRCLE)
                            text {{task.clone()}}
                        }
                    }
                }
            }
        }
    }
}
