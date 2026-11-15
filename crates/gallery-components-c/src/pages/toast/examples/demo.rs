use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToastDemo() -> impl IntoView {
    let toasts = use_toaster();
    let scheduled = RwSignal::new_local(0_u32);

    let add = move |_: &mut EventCx<'_, events::Click>| {
        scheduled.update(|count| *count += 1);
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("Event has been created")
                    .description("Sunday, December 03, 2023 at 9:00 AM")
                    .action("Undo", move || {
                        scheduled.update(|count| *count = count.saturating_sub(1))
                    }),
            );
        }
    };

    view! {
        row(class = "doc-row") {
            Button(variant = ButtonVariant::Outline, class = "toast-demo-trigger", on:click = add) {
                Lucide(icon = lucide::CALENDAR)
                "Add to calendar"
            }
            Badge(variant = BadgeVariant::Secondary) {
                {move || match scheduled.get() {
                    1 => "1 event scheduled".to_owned(),
                    count => format!("{count} events scheduled"),
                }}
            }
        }
    }
}
