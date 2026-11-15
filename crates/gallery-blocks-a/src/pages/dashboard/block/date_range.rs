use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::{TODAY, short_date};

/// A button showing the chosen dates that opens a two-month range calendar.
///
/// Built from `Popover` and `Calendar` rather than `DatePicker`, so the button can show the
/// compact `Sep 16 – Oct 15, 2026` instead of two dates written out in full.
#[component]
pub fn DateRangePicker(range: RwSignal<Option<DateRange>, LocalStorage>) -> impl IntoView {
    let label = move || match range.get() {
        Some(DateRange { from, to: Some(to) }) => {
            format!("{} – {}, {}", short_date(from), short_date(to), to.year())
        }
        Some(DateRange { from, to: None }) => format!("{} – …", short_date(from)),
        None => "Pick a range".to_owned(),
    };

    view! {
        Popover {
            PopoverTrigger(variant = ButtonVariant::Outline, class = "dash-range") {
                Lucide(icon = lucide::CALENDAR, size = IconSize::Sm)
                // A fixed-width label: picking a range never resizes the button, so the period
                // tabs beside it stay put.
                text(class = "dash-range__label") {{label}}
            }
            PopoverContent(
                placement = Placement::new(Side::Bottom, Align::End),
                class = "dash-range__popover"
            ) {
                Calendar(
                    mode = CalendarMode::Range,
                    range = range,
                    months = 2_usize,
                    default_month = TODAY.add_months(-1),
                    today = TODAY,
                    label = "Date range"
                )
            }
        }
    }
}
