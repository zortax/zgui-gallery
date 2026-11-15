//! The Date Picker page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::available::DatePickerAvailableProps;
use examples::booking::DatePickerBookingProps;
use examples::controlled::DatePickerControlledProps;
use examples::demo::DatePickerDemoProps;
use examples::label::DatePickerLabelProps;
use examples::open::DatePickerOpenProps;
use examples::range::DatePickerRangeProps;
use examples::signal::DatePickerSignalProps;
use examples::states::DatePickerStatesProps;
use examples::uncontrolled::DatePickerUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<Option<Date>>",
        "Unbound",
        "The selected day in Single mode, when controlled. An RwSignal binds both ways; Binding::controlled(read, write) can accept or reject each choice."
    ),
    prop!(
        "default_value",
        "Option<Date>",
        "None",
        "The initial day when uncontrolled. Also the month the calendar opens on."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<Option<Date>>>",
        "None",
        "Called with the new day when the selection changes."
    ),
    prop!(
        "mode",
        "CalendarMode",
        "Single",
        "Single closes on the first press; Range stays open until both ends are selected."
    ),
    prop!(
        "range",
        "Binding<Option<DateRange>>",
        "Unbound",
        "The selected span in Range mode, when controlled."
    ),
    prop!(
        "default_range",
        "Option<DateRange>",
        "None",
        "The initial span when uncontrolled."
    ),
    prop!(
        "on_range_change",
        "Option<UnsyncCallback<Option<DateRange>>>",
        "None",
        "Called with the new span after each press in Range mode."
    ),
    prop!(
        "months",
        "usize",
        "1",
        "Number of months shown side by side."
    ),
    prop!(
        "open",
        "Binding<bool>",
        "Unbound",
        "Whether the calendar is open, when controlled."
    ),
    prop!(
        "on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when the calendar opens or closes."
    ),
    prop!(
        "today",
        "Option<Date>",
        "None",
        "The day marked as today. The picker reads no clock."
    ),
    prop!(
        "available",
        "Option<DateFilter>",
        "None",
        "Which days can be selected: Rc<dyn Fn(Date) -> bool>."
    ),
    prop!(
        "placeholder",
        "String",
        "\"Pick a date\"",
        "Trigger text while no date is selected."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the trigger."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "Accessible name of the trigger and the calendar."
    ),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "The element whose text names the trigger."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the trigger, for focus or a Label's control."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes on the outer box (zui-date-picker). The trigger is .zui-date-picker__trigger, 192px wide by default."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded to the trigger."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "On the trigger, opens the calendar.",
    },
    KeyDoc {
        keys: &["Tab", "Shift+Tab"],
        action: "While open, moves between the month buttons and the grid. Focus is trapped.",
    },
    KeyDoc {
        keys: &["←", "→", "↑", "↓"],
        action: "Moves by a day or a week, across months.",
    },
    KeyDoc {
        keys: &["PageUp", "PageDown"],
        action: "Moves a month; with Shift, a year.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves to the start or end of the week.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "In the grid, selects the focused day and closes the picker (in Range mode, after the second day).",
    },
    KeyDoc {
        keys: &["Esc"],
        action: "Closes and returns focus to the trigger.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Date Picker",
            lead = "A date field that opens a calendar.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::date_picker", "zgui-ui::calendar"]
        ) {
            Example(min_height = "220px", files = sources!["examples/demo.rs", "examples/demo.css"]) { DatePickerDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Placeholder, value and disabled", description = "A placeholder, a `default_value` and a disabled picker.", files = sources!["examples/states.rs", "examples/wide.css"]) {
                    DatePickerStates()
                }
                Example(title = "With a label", description = "A `Label` pointed at the trigger with `control`, and `labelled_by` on the picker.", files = sources!["examples/label.rs", "examples/label.css"]) {
                    DatePickerLabel()
                }
                Example(title = "Date range", description = "`CalendarMode::Range` with two months. Closes once both ends are selected.", files = sources!["examples/range.rs", "examples/range.css"]) {
                    DatePickerRange()
                }
                Example(title = "Available days", description = "Only Tuesday to Friday in the next three weeks are available.", files = sources!["examples/available.rs", "examples/wide.css"]) {
                    DatePickerAvailable()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` and `on_open_change` report changes.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    DatePickerUncontrolled()
                }
                Example(title = "Shared signal", description = "Buttons and the picker write the same `RwSignal`.", files = sources!["examples/signal.rs", "examples/state.css"]) {
                    DatePickerSignal()
                }
                Example(title = "Controlled", description = "Two pickers with `Binding::controlled`. A return before the departure is rejected, and moving the departure past the return clears it.", files = sources!["examples/controlled.rs", "examples/flight.css"]) {
                    DatePickerControlled()
                }
                Example(title = "Controlled open state", description = "`open` bound to an `RwSignal`, opened from a button.", files = sources!["examples/open.rs", "examples/open.css"]) {
                    DatePickerOpen()
                }
                Example(title = "Appointment form", description = "A date picker without weekends and a time `Select`, in a `Card`.", files = sources!["examples/booking.rs", "examples/booking.css"]) {
                    DatePickerBooking()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "DatePicker")
                Prose(text = "`Date`, `DateRange`, `DateFilter` and `Locale` are documented with the Calendar.")
                row(class = "doc-row") {
                    PageLink(to = "calendar") {"Calendar"}
                }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The trigger is a button whose value is the selected date in words (Tuesday 20 October 2026). The calendar opens in a labelled dialog that traps focus and returns it to the trigger on close.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let due = RwSignal::new_local(None::<Date>);

view! {
    DatePicker(value = due, label = "Due date", placeholder = "Pick a date")
}"#;
