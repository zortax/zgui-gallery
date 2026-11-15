use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::Priority;

/// Three bars filled up to the priority, or an alert mark when it is urgent.
#[component]
pub fn PriorityMark(priority: Priority) -> impl IntoView {
    let label = format!("{} priority", priority.title());
    let filled = match priority {
        Priority::Low => 1,
        Priority::Medium => 2,
        Priority::High | Priority::Urgent => 3,
    };
    let bars = (1..=3)
        .map(|bar| {
            let on = (bar <= filled).then(|| "true".to_owned());
            view! { box(class = "kanban-priority__bar", attr:data-on = on) }.into_view()
        })
        .collect::<Vec<_>>();

    if priority == Priority::Urgent {
        return AnyView::new(view! {
            box(class = "kanban-priority", attr:data-urgent = "true", a11y:label = label) {
                Lucide(icon = lucide::OCTAGON_ALERT, size = IconSize::Sm)
            }
        });
    }
    AnyView::new(view! {
        row(class = "kanban-priority", a11y:label = label) {{bars}}
    })
}
