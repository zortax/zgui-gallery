use zgui::prelude::*;
use zgui::{component, view};

use super::method::Method;

/// A method as a coloured label of fixed width, so the names after it line up.
#[component]
pub fn MethodChip(#[prop(into)] method: Signal<Method, LocalStorage>) -> impl IntoView {
    view! {
        text(class = "apic-chip", attr:data-method = move || Some(method.get().tone())) {
            {move || method.get().short()}
        }
    }
}
