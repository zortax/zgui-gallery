use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

/// A dialog's message line, which is always there: a hint while the form is fine, and what is
/// wrong when it is not. The two share one cell and cross-fade, so a problem appearing or going
/// away never moves the buttons under it.
#[component]
pub fn HintLine(
    hint: Signal<String, LocalStorage>,
    problem: Signal<Option<String>, LocalStorage>,
) -> impl IntoView {
    let wrong = move || problem.with(Option::is_some);
    let shown = move |on: bool| on.then(|| "true".to_owned());

    view! {
        stack(class = "dpart-hint", a11y:live = zgui::vocab::Live::Polite) {
            row(class = "dpart-hint__layer", attr:data-shown = move || shown(!wrong())) {
                Lucide(icon = lucide::INFO, size = IconSize::Sm)
                box(class = "dpart-hint__text") {{move || hint.get()}}
            }
            row(class = "dpart-hint__layer dpart-hint__layer--error", attr:data-shown = move || shown(wrong())) {
                Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm)
                box(class = "dpart-hint__text") {{move || problem.get().unwrap_or_default()}}
            }
        }
    }
}
