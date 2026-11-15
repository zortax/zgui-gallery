use zgui::prelude::*;
use zgui::{component, view};

use super::console::Console;
use super::data::JOURNAL;
use super::line::{clock, grouped};
use super::scope::Range;

/// The line under the console: whether lines are coming in, how many are shown, the rate, and
/// whether the view follows the newest line.
///
/// Every number has a slot sized for its widest value in tabular figures, and the two pairs of
/// words that alternate — Live and Paused, Following and Scrolled back — are stacked in one cell
/// each with only the current word visible.
#[component]
pub fn StatusBar(console: Console) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let live = move || on(console.streaming.get());
    let paused = move || on(!console.streaming.get());
    let following = move || on(console.following.get());
    let back = move || on(!console.following.get());
    let shown = move || {
        format!(
            "{} of {}",
            grouped(console.shown()),
            grouped(console.total.get())
        )
    };
    let rate = move || format!("{:.1} lines/s", console.rate.get());
    let buffered = move || format!("{} waiting", grouped(console.buffered.get()));
    let since = move || match console.range.get() {
        Range::Boot => "Since boot, 08:12:41".to_owned(),
        _ => format!("Since {}", clock(console.since.get(), false)),
    };

    view! {
        row(class = "logcon-status", a11y:role = {Role::Status}) {
            stack(class = "logcon-status__slot") {
                row(class = "logcon-status__word", attr:data-on = live) {
                    box(class = "logcon-status__dot logcon-status__dot--live")
                    text {"Live"}
                }
                row(class = "logcon-status__word", attr:data-on = paused) {
                    box(class = "logcon-status__dot")
                    text {"Paused"}
                }
            }
            row(class = "logcon-status__item") {
                text {"Lines"}
                text(class = "logcon-status__value logcon-status__shown") {{move || shown()}}
            }
            text(class = "logcon-status__value logcon-status__rate") {{move || rate()}}
            stack(class = "logcon-status__slot logcon-status__follow") {
                text(class = "logcon-status__word", attr:data-on = following) {"Following newest"}
                text(class = "logcon-status__word", attr:data-on = back) {"Scrolled back"}
            }
            // Reserved and faded in, so the words after it never move when lines start waiting.
            text(
                class = "logcon-status__value logcon-status__waiting",
                attr:data-on = move || on(console.buffered.get() > 0)
            ) {{move || buffered()}}
            spacer()
            text(class = "logcon-status__since") {{move || since()}}
            text(class = "logcon-status__journal") {{JOURNAL}}
        }
    }
}
