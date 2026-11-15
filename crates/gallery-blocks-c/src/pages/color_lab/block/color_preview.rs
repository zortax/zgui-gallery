use zgui::prelude::*;
use zgui::{component, view};

use super::checkerboard::CheckerboardProps;
use super::lab::Lab;

/// The new colour over the one it replaces, the way a paint program shows them. Pressing the
/// old half goes back to it.
#[component]
pub fn ColorPreview(lab: Lab) -> impl IntoView {
    view! {
        stack(class = "lab-preview") {
            Checkerboard()
            column(class = "lab-preview__halves") {
                box(
                    class = "lab-preview__new",
                    style:background-color = move || Some(lab.paint.get().css()),
                    a11y:label = move || format!("New colour {}", lab.paint.get().to_hex())
                )
                control(
                    class = "lab-preview__old",
                    style:background-color = move || Some(lab.previous().css()),
                    a11y:role = {Role::Button},
                    a11y:label = move || format!("Go back to {}", lab.previous().to_hex()),
                    on:click = move |_| lab.pick(lab.previous())
                )
            }
        }
    }
}
