use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

/// What a form says about its input, on a line that is always there: a hint while there is
/// nothing to say, what will happen when the input is good, and what is wrong when it is not.
/// The three share one cell and cross-fade, so the buttons under the line never move.
#[component]
pub fn HintLine(
    hint: &'static str,
    /// What the input will do, when it is good.
    ready: Signal<Option<String>, LocalStorage>,
    problem: Signal<Option<String>, LocalStorage>,
) -> impl IntoView {
    let wrong = move || problem.with(Option::is_some);
    let good = move || !wrong() && ready.with(Option::is_some);
    let shown = move |on: bool| on.then(|| "true".to_owned());

    view! {
        stack(class = "xfer-hint", a11y:live = zgui::vocab::Live::Polite) {
            row(class = "xfer-hint__layer", attr:data-shown = move || shown(!wrong() && !good())) {
                Lucide(icon = lucide::INFO, size = IconSize::Sm)
                box(class = "xfer-hint__text") {{hint}}
            }
            row(class = "xfer-hint__layer xfer-hint__layer--ready", attr:data-shown = move || shown(good())) {
                Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm)
                box(class = "xfer-hint__text") {{move || ready.get().unwrap_or_default()}}
            }
            row(class = "xfer-hint__layer xfer-hint__layer--error", attr:data-shown = move || shown(wrong())) {
                Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm)
                box(class = "xfer-hint__text") {{move || problem.get().unwrap_or_default()}}
            }
        }
    }
}
