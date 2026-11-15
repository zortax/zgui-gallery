use zgui::prelude::*;
use zgui::{component, view};

/// How strong a password is, from 0 to 4: length, a number, a capital and a symbol.
fn strength(password: &str) -> usize {
    [
        password.chars().count() >= 8,
        password.chars().any(|c| c.is_ascii_digit()),
        password.chars().any(|c| c.is_uppercase()),
        password.chars().any(|c| !c.is_alphanumeric()),
    ]
    .iter()
    .filter(|met| **met)
    .count()
}

/// Four bars that fill as the password gets stronger, and a word for it.
#[component]
pub fn PasswordMeter(password: RwSignal<String, LocalStorage>) -> impl IntoView {
    let score = move || password.with(|p| strength(p));
    let word = move || match (password.with(String::is_empty), score()) {
        (true, _) => "",
        (_, 0 | 1) => "Weak",
        (_, 2) => "Fair",
        (_, 3) => "Good",
        _ => "Strong",
    };
    // Every word sits in one cell and only the current one shows, so the cell is as wide as
    // "Strong" from the start and the bars beside it never change length.
    let words = ["Weak", "Fair", "Good", "Strong"]
        .into_iter()
        .map(|w| {
            view! {
                text(
                    class = "onboarding-meter__word",
                    attr:data-on = move || (word() == w).then(|| "true".to_owned())
                ) {{w}}
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let bars = (1..=4)
        .map(|bar| {
            view! {
                box(
                    class = "onboarding-meter__bar",
                    attr:data-on = move || (score() >= bar).then(|| "true".to_owned())
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "onboarding-meter", attr:data-score = move || Some(score().to_string())) {
            row(class = "onboarding-meter__bars") {{bars}}
            stack(class = "onboarding-meter__words") {{words}}
        }
    }
}
