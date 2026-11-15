use zgui::prelude::*;
use zgui::{component, view};

use super::latch::hold;

/// A section's heading in a list or the grid, placed with `translateY` like the rows under it.
/// Once its section is gone it keeps its last place and fades there.
#[component]
pub fn Heading(title: &'static str, place: Signal<Option<f32>, LocalStorage>) -> impl IntoView {
    let y = hold(move || place.get(), 0.0);
    let transform = move || Some(format!("translateY({}px)", y()));

    view! {
        box(
            class = "launcher-head",
            style:transform = transform,
            attr:data-hidden = move || Some(place.get().is_none().to_string()),
            a11y:role = {Role::Heading}
        ) {
            text {{title}}
        }
    }
}
