use zgui::prelude::*;
use zgui::{component, view};

/// A field's error line. The line is always there, at one line's height, and the message fades
/// in on it, so an error never pushes the fields under it down.
#[component]
pub fn FieldProblem(
    #[prop(into)] message: Signal<Option<&'static str>, LocalStorage>,
) -> impl IntoView {
    view! {
        text(
            class = "onboarding-problem",
            attr:data-shown = move || message.with(Option::is_some).then(|| "true".to_owned()),
            a11y:live = zgui::vocab::Live::Polite
        ) {{move || message.get().unwrap_or_default()}}
    }
}
