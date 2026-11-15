use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");
const TODAY: Date = Date::clamped(2026, 10, 15);
const MAX_NIGHTS: i64 = 7;

#[component]
pub fn CalendarControlled() -> impl IntoView {
    install_stylesheet("example-calendar-state", CSS);
    let stay = RwSignal::new_local(None::<DateRange>);
    let notice = RwSignal::new_local(None::<String>);
    // The parent decides every press: a stay longer than a week is refused, and the
    // calendar keeps showing the first night until a closer check-out is chosen.
    let binding = Binding::controlled(stay, move |next: Option<DateRange>| {
        if let Some(DateRange { from, to: Some(to) }) = next {
            let nights = to.to_days() - from.to_days();
            if nights > MAX_NIGHTS {
                notice.set(Some(format!(
                    "{nights} nights is over the {MAX_NIGHTS}-night limit."
                )));
                return;
            }
        }
        notice.set(None);
        stay.set(next);
    });

    view! {
        column(class = "calendar-state") {
            Calendar(
                mode = CalendarMode::Range,
                range = binding,
                default_month = TODAY,
                today = TODAY,
                label = "Holiday"
            )
            row(class = "calendar-state__readout") {
                text {"range"}
                text(class = "calendar-state__value") {
                    {move || match stay.get() {
                        None => "None".to_owned(),
                        Some(DateRange { from, to: None }) => format!("{from} → …"),
                        Some(DateRange { from, to: Some(to) }) => format!("{from} → {to}"),
                    }}
                }
            }
            {move || notice.get()}
        }
    }
}
