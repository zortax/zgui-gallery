use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::{HOST, THREADS};
use super::format::{duration, grouped};
use super::stats::summary;

/// The capture at a glance, most important first.
///
/// The bar is one wrapping line of fixed height that clips: where the pane is too narrow, the
/// items that do not fit wrap onto a second line nobody sees, so an item goes whole instead of
/// being cut at the edge. The host gives way first, then the counts from the end.
#[component]
pub fn StatusBar() -> impl IntoView {
    let summary = summary(capture());
    let items = [
        ("Frames", grouped(summary.frames), "frames"),
        ("Duration", duration(summary.duration), "duration"),
        ("Average", duration(summary.mean), "mean"),
        ("p99", duration(summary.p99), "p99"),
        ("Over 16.7 ms", grouped(summary.slow), "slow"),
        ("Spans", grouped(summary.spans), "spans"),
        ("Threads", THREADS.len().to_string(), "threads"),
    ];
    let cells = items
        .into_iter()
        .map(|(label, value, key)| {
            view! {
                row(class = format!("prof-status__item prof-status__item--{key}")) {
                    text(class = "prof-status__label") {{label}}
                    text(class = "prof-status__value") {{value}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "prof-status", a11y:role = {Role::Status}) {
            box(class = "prof-status__dot")
            text(class = "prof-status__state") {"Capture loaded"}
            {cells}
            text(class = "prof-status__host") {{HOST}}
        }
    }
}
