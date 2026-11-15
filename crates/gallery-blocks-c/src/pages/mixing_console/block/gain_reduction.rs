use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;

/// The deepest reduction the meter shows, in dB.
const RANGE: f64 = 12.0;
const MARKS: [(f64, &str); 5] = [(0.0, "0"), (3.0, "3"), (6.0, "6"), (9.0, "9"), (12.0, "12")];

/// How hard the master's limiter is working: a bar that hangs from the top, scaled with
/// `transform: scaleY` from the top of a fixed track, with its own linear scale.
#[component]
pub fn GainReduction(mixer: Mixer) -> impl IntoView {
    let fill = move || {
        let depth = (mixer.reduction.get() / RANGE).clamp(0.0, 1.0);
        Some(format!("scaleY({depth:.4})"))
    };
    let marks = MARKS.map(|(db, label)| {
        view! {
            box(class = "mx-gr__mark", style:top = format!("{:.3}%", db / RANGE * 100.0)) {
                text(class = "mx-gr__label") {{label}}
            }
        }
        .into_view()
    });
    view! {
        row(class = "mx-gr", a11y:hidden = true) {
            box(class = "mx-gr__track") {
                box(class = "mx-gr__fill", style:transform = fill)
            }
            box(class = "mx-gr__scale") {
                {marks.into_iter().collect::<Vec<_>>()}
            }
        }
    }
}
