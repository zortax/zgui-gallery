use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("open.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerOpen() -> impl IntoView {
    install_stylesheet("example-date-picker-open", CSS);
    // `open` binds like `value`: the button opens the same surface the trigger does.
    let open = RwSignal::new_local(false);
    let meeting = RwSignal::new_local(Some(Date::clamped(2026, 10, 20)));

    view! {
        row(class = "meeting") {
            box(class = "meeting__icon") {
                Lucide(icon = lucide::CALENDAR_DAYS)
            }
            column(class = "meeting__text") {
                text(class = "meeting__title") {"Design review"}
                DatePicker(value = meeting, open = open, today = TODAY, label = "Meeting date")
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "shot-reschedule", // gallery:hide
                on:click = move |_| open.set(true)
            ) {"Reschedule"}
        }
    }
}
