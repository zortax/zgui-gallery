use zgui::prelude::*;
use zgui::{component, view};

use super::format::decibels;
use super::synth::{FLOOR, Synth};

/// The meter's top, in dBFS.
const CEILING: f64 = 6.0;

fn along(db: f64) -> f64 {
    ((db - FLOOR) / (CEILING - FLOOR)).clamp(0.0, 1.0)
}

/// The output meter: a bar per side and the peak, held for a moment and read out in a slot of
/// fixed width. Each bar is its full gradient under a cover that `scaleX` shrinks from the
/// right, and the peak line rides a full-width layer moved with `translateX`, so the meter lays
/// nothing out however often it moves.
#[component]
pub fn OutputMeter(synth: Synth) -> impl IntoView {
    let live = synth.live;
    let bar = move |side: usize| {
        let cover = move || {
            Some(format!(
                "scaleX({:.4})",
                1.0 - along(live.level[side].get())
            ))
        };
        view! {
            box(class = "syn-meter__track") {
                box(class = "syn-meter__cover", style:transform = cover)
            }
        }
        .into_view()
    };
    let peak = move || {
        Some(format!(
            "translateX({:.3}%)",
            along(live.peak.get()) * 100.0
        ))
    };

    view! {
        column(
            class = "syn-stat syn-meter",
            a11y:role = {Role::Meter},
            a11y:label = "Output level"
        ) {
            row(class = "syn-meter__top") {
                text(class = "syn-stat__label") {"Output"}
                text(class = "syn-stat__value syn-meter__value") {
                    {move || decibels(live.peak.get())}
                }
            }
            stack(class = "syn-meter__bars", a11y:hidden = true) {
                column(class = "syn-meter__sides") {
                    {bar(0)}
                    {bar(1)}
                }
                box(class = "syn-meter__peak", style:transform = peak) {
                    box(class = "syn-meter__peak-line")
                }
            }
        }
    }
}
