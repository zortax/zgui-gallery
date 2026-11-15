use core::time::Duration;

use zgui::prelude::*;
use zgui::view::IntervalHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn StoredStopwatch() -> impl IntoView {
    install_stylesheet(
        "example-reactivity-stopwatch",
        include_str!("stopwatch.css"),
    );
    let tenths = RwSignal::new(0_u32);
    let laps = RwSignal::new(Vec::<u32>::new());

    // The interval handle is state nothing displays. A stored value keeps it without tracking,
    // and dropping it (or the component) cancels the interval.
    let ticking = StoredValue::new_local(None::<IntervalHandle>);
    let running = RwSignal::new(false);
    // A listener has no window scope of its own, so take the window's timers in the body.
    let timers = Timers::current();

    let toggle = move |_: &mut EventCx<'_, events::Click>| {
        if running.get_untracked() {
            ticking.set_value(None);
            running.set(false);
        } else if let Some(timers) = &timers {
            let handle = timers.set_interval(Duration::from_millis(100), move || {
                tenths.update(|t| *t += 1);
            });
            ticking.set_value(Some(handle));
            running.set(true);
        }
    };

    view! {
        column(class = "stopwatch") {
            text(class = "stopwatch__time") {{move || clock(tenths.get())}}
            row(class = "stopwatch__actions") {
                Button(on:click = toggle) {{move || if running.get() { "Stop" } else { "Start" }}}
                Button(
                    variant = ButtonVariant::Outline,
                    disabled = Signal::derive_local(move || !running.get()),
                    on:click = move |_| laps.update(|laps| laps.push(tenths.get_untracked()))
                ) {"Lap"}
                Button(
                    variant = ButtonVariant::Ghost,
                    on:click = move |_| {
                        tenths.set(0);
                        laps.update(Vec::clear);
                    }
                ) {"Reset"}
            }
            column(class = "stopwatch__laps") {
                for lap in move || laps.get().into_iter().enumerate().rev().collect::<Vec<_>>(),
                    key = |lap: &(usize, u32)| lap.0 {
                    row(class = "stopwatch__lap") {
                        text {{format!("Lap {}", lap.0 + 1)}}
                        spacer()
                        text(class = "stopwatch__lap-time") {{clock(lap.1)}}
                    }
                }
            }
        }
    }
}

/// `754` tenths of a second as `01:15.4`.
fn clock(tenths: u32) -> String {
    format!(
        "{:02}:{:02}.{}",
        tenths / 600,
        tenths / 10 % 60,
        tenths % 10
    )
}
