use zgui::prelude::*;
use zgui::{component, view};

use super::taper;

/// One side of a meter. The track never changes size: the lit gradient fills it, a cover
/// scaled with `transform: scaleY` from the top hides what is above the level, and the peak
/// line is a full-height layer translated down to the held peak. Scaling the cover rather than
/// the gradient keeps every colour at its own level, as on a hardware meter.
#[component]
pub fn MeterBar(
    level: RwSignal<f64, LocalStorage>,
    hold: RwSignal<f64, LocalStorage>,
) -> impl IntoView {
    let cover = move || {
        let lit = taper::position(level.get());
        Some(format!("scaleY({:.4})", 1.0 - lit))
    };
    let peak = move || {
        let at = taper::position(hold.get());
        Some(format!("translateY({:.3}%)", (1.0 - at) * 100.0))
    };
    view! {
        box(class = "mx-bar") {
            box(class = "mx-bar__lit")
            box(class = "mx-bar__cover", style:transform = cover)
            box(
                class = "mx-bar__hold",
                attr:data-over = move || (hold.get() > 0.0).then(|| "true".to_owned()),
                style:transform = peak
            )
        }
    }
}
