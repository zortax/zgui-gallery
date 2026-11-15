use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn CalendarSignal() -> impl IntoView {
    install_stylesheet("example-calendar-state", CSS);
    // Shared both ways: a press on a day writes it, and so do the shortcuts.
    let due = RwSignal::new_local(Some(TODAY.add_days(7)));
    let shift = move |days: i32| due.update(|d| *d = d.map(|date| date.add_days(days)));

    view! {
        column(class = "calendar-state") {
            Calendar(value = due, today = TODAY, label = "Due date")
            row(class = "calendar-state__readout") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| due.set(Some(TODAY))
                ) {"Today"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| shift(-1)
                ) {"− 1 day"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| shift(1)
                ) {"+ 1 day"}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    on:click = move |_| due.set(None)
                ) {"Clear"}
            }
            row(class = "calendar-state__readout") {
                text {"due"}
                text(class = "calendar-state__value") {
                    {move || due.get().map_or("None".to_owned(), |date| date.to_iso())}
                }
            }
        }
    }
}
