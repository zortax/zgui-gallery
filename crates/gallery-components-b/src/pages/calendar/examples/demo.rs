use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");
/// zgui-ui reads no clock: "today" is whatever the application says it is.
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn CalendarDemo() -> impl IntoView {
    install_stylesheet("example-calendar-demo", CSS);
    let date = RwSignal::new_local(Some(Date::clamped(2026, 10, 22)));
    let locale = Locale::current();

    view! {
        column(class = "calendar-demo") {
            Calendar(value = date, today = TODAY, label = "Delivery", class = "calendar-demo__grid")
            text(class = "calendar-demo__chosen") {
                {move || match date.get() {
                    Some(day) => format!("Delivery on {}", locale.day_label(day)),
                    None => "Choose a delivery date".to_owned(),
                }}
            }
        }
    }
}
