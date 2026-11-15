use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::flag;

/// A dot that follows a moving point across a plot, such as a note along its envelope.
///
/// The dot rides on two full-size layers, one moved across with `translateX` and one moved up
/// and down with `translateY`. A percentage in a transform is of the element's own size, so on
/// a layer as large as the plot it is a percentage of the plot, and sixty moves a second lay
/// nothing out.
#[component]
pub fn Playhead(head: RwSignal<Option<(f64, f64)>, LocalStorage>) -> impl IntoView {
    let across = move || {
        head.get()
            .map(|(x, _)| format!("translateX({:.3}%)", x * 100.0))
    };
    let up = move || {
        head.get()
            .map(|(_, y)| format!("translateY({:.3}%)", (1.0 - y) * 100.0))
    };
    view! {
        box(
            class = "syn-playhead",
            attr:data-shown = move || flag(head.get().is_some()),
            style:transform = across,
            a11y:hidden = true
        ) {
            box(class = "syn-playhead__layer", style:transform = up) {
                box(class = "syn-playhead__dot")
            }
        }
    }
}
