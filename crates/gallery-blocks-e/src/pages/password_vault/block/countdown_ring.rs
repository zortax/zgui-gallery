use zgui::prelude::*;
use zgui::{component, view};

/// A ring that empties over `period` seconds.
///
/// The sweep is a registered custom property (`@property --vault-sweep` in `block.css`) that
/// a keyframe animation runs from 1 to 0, and the ring's `conic-gradient` reads it. The engine
/// interpolates the number every frame; no Rust runs while the ring moves. `elapsed` starts
/// the animation part of the way through, with a negative `animation-delay`. It runs once: a
/// new countdown is a new ring, since a fresh element starts its animation from the beginning.
#[component]
pub fn CountdownRing(period: f64, #[prop(default = 0.0)] elapsed: f64) -> impl IntoView {
    let timing = format!(
        "animation-duration: {period}s; animation-delay: {:.3}s;",
        -elapsed
    );

    view! {
        box(class = "vault-ring", style = timing, a11y:hidden = true) {
            box(class = "vault-ring__hole")
        }
    }
}
