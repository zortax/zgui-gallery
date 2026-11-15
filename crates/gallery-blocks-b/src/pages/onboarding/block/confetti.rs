use zgui::prelude::*;
use zgui::{component, view};

/// How many pieces fall.
const PIECES: usize = 36;

/// Confetti that falls once, drawn as small boxes on CSS keyframes. Each piece gets its own
/// column, delay, fall time, spin and one of the theme's chart colours, picked by a cheap
/// deterministic spread rather than randomness.
#[component]
pub fn Confetti() -> impl IntoView {
    let pieces = (0..PIECES)
        .map(|i| {
            let left = (i * 37 % 100) as f32 + 0.5;
            let delay = (i * 53 % 40) as f32 / 100.0;
            let fall = 1.6 + (i * 29 % 12) as f32 / 10.0;
            let spin = (i * 71 % 360) as i32;
            let tone = i % 5 + 1;
            let shape = if i % 3 == 0 { "round" } else { "strip" };
            view! {
                box(
                    class = "confetti__piece",
                    attr:data-tone = Some(tone.to_string()),
                    attr:data-shape = shape,
                    style:left = Some(format!("{left}%")),
                    style:animation-delay = Some(format!("{delay}s")),
                    style:animation-duration = Some(format!("{fall}s")),
                    var:--spin = Some(format!("{spin}deg"))
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        box(class = "confetti", a11y:hidden = true) {{pieces}}
    }
}
