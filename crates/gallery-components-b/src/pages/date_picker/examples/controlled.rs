use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("flight.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerControlled() -> impl IntoView {
    install_stylesheet("example-date-picker-flight", CSS);
    let depart = RwSignal::new_local(Some(Date::clamped(2026, 10, 23)));
    let back = RwSignal::new_local(Some(Date::clamped(2026, 10, 30)));
    let notice = RwSignal::new_local(None::<&'static str>);

    // Moving the departure past the return clears the return.
    let departing = Binding::controlled(depart, move |next: Option<Date>| {
        if let (Some(next), Some(ret)) = (next, back.get_untracked())
            && ret < next
        {
            back.set(None);
        }
        depart.set(next);
    });
    // A return before the departure is refused.
    let returning = Binding::controlled(back, move |next: Option<Date>| {
        match (next, depart.get_untracked()) {
            (Some(next), Some(out)) if next < out => notice.set(Some("Return before departure")),
            _ => {
                notice.set(None);
                back.set(next);
            }
        }
    });

    view! {
        column(class = "flight") {
            row(class = "flight__route") {
                text(class = "flight__city") {"Lisbon"}
                Lucide(icon = lucide::PLANE)
                text(class = "flight__city") {"Reykjavík"}
            }
            row(class = "flight__dates") {
                column(class = "flight__field") {
                    text(class = "flight__label") {"Depart"}
                    DatePicker(value = departing, today = TODAY, label = "Departure date")
                }
                column(class = "flight__field") {
                    text(class = "flight__label") {"Return"}
                    DatePicker(
                        value = returning,
                        today = TODAY,
                        label = "Return date",
                        placeholder = "One way"
                    )
                }
            }
            text(class = "flight__notice") {
                {move || notice.get().map(|why| format!("{why}: pick a later day."))}
            }
        }
    }
}
