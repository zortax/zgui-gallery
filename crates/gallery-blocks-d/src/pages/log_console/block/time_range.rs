use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;
use super::scope::Range;

/// Last 15 minutes, last hour, or the whole boot: exactly one of them.
///
/// The group is controlled: it reports what was pressed and the console decides. Pressing the
/// range that is already on would leave a single-selection group empty, and a log always
/// covers some range, so that write is simply not taken.
#[component]
pub fn TimeRange(console: Console) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || vec![console.range.get().key().to_owned()]),
        move |keys: Vec<String>| {
            if let Some(range) = keys.first().and_then(|key| Range::from_key(key)) {
                console.set_range(range);
            }
        },
    );

    view! {
        ToggleGroup(
            value = value,
            selection = ToggleSelection::Single,
            variant = ToggleVariant::Outline,
            size = ToggleSize::Sm,
            label = "Time range",
            class = "logcon-range"
        ) {
            ToggleGroupItem(value = "15m", label = "Last 15 minutes", class = "logcon-range__15m") {"15 min"}
            ToggleGroupItem(value = "1h", label = "Last hour", class = "logcon-range__1h") {"1 hour"}
            ToggleGroupItem(value = "boot", label = "This boot", class = "logcon-range__boot") {"Boot"}
        }
    }
}
