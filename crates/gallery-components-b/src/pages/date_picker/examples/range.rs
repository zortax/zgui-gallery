use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("range.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerRange() -> impl IntoView {
    install_stylesheet("example-date-picker-range", CSS);
    let stay = RwSignal::new_local(None::<DateRange>);
    let guests = RwSignal::new_local(String::from("2"));
    let nights = move || {
        stay.get()
            .and_then(|span| span.to.map(|to| to.to_days() - span.from.to_days()))
            .unwrap_or(0)
    };

    view! {
        Card(class = "stay") {
            CardHeader {
                CardTitle {"Cabin by the lake"}
                CardDescription {"€165 a night · free cancellation for 48 hours"}
            }
            CardContent(class = "stay__fields") {
                // In Range mode the picker stays open until both ends are chosen.
                DatePicker(
                    mode = CalendarMode::Range,
                    range = stay,
                    months = 2_usize,
                    today = TODAY,
                    label = "Dates",
                    placeholder = "Check-in – check-out",
                    class = "stay__dates"
                )
                NativeSelect(value = guests, a11y:label = "Guests") {
                    NativeSelectOption(value = "1") {"1 guest"}
                    NativeSelectOption(value = "2") {"2 guests"}
                    NativeSelectOption(value = "3") {"3 guests"}
                    NativeSelectOption(value = "4") {"4 guests"}
                }
            }
            CardFooter(class = "stay__footer") {
                text(class = "stay__total") {
                    {move || match nights() {
                        0 => "Choose your dates".to_owned(),
                        n => format!("{n} nights · €{}", n * 165),
                    }}
                }
                Button(disabled = Signal::derive_local(move || nights() == 0)) {
                    Lucide(icon = lucide::CALENDAR_CHECK)
                    "Reserve"
                }
            }
        }
    }
}
