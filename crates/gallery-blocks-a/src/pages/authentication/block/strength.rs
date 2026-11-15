use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A rule's description and the test a password must pass to meet it.
type Rule = (&'static str, fn(&str) -> bool);

/// What a strong password has.
const RULES: &[Rule] = &[
    ("At least 8 characters", |text| text.chars().count() >= 8),
    ("An uppercase letter", |text| {
        text.chars().any(char::is_uppercase)
    }),
    ("A number", |text| text.chars().any(|c| c.is_ascii_digit())),
    ("A symbol", |text| {
        text.chars().any(|c| !c.is_alphanumeric())
    }),
];

/// The levels a password can reach, and the word shown for each.
const LEVELS: &[(&str, &str)] = &[
    ("weak", "Weak"),
    ("fair", "Fair"),
    ("good", "Good"),
    ("strong", "Strong"),
];

/// How many of the rules `password` meets.
pub fn score(password: &str) -> usize {
    RULES.iter().filter(|(_, met)| met(password)).count()
}

/// A meter of how strong the password is, and the rules it still misses.
#[component]
pub fn PasswordStrength(#[prop(into)] password: Signal<String, LocalStorage>) -> impl IntoView {
    let points = Memo::new(move |_| password.with(|text| score(text)));
    let level = move || match points.get() {
        0 | 1 => "weak",
        2 => "fair",
        3 => "good",
        _ => "strong",
    };
    let percent = Signal::derive_local(move || Some(points.get() as f64 * 25.0));

    view! {
        column(
            class = "auth-strength",
            attr:data-level = move || {
                password.with(|text| !text.is_empty()).then(|| level().to_owned())
            }
        ) {
            row(class = "auth-strength__head") {
                Progress(value = percent, label = "Password strength", class = "auth-strength__bar")
                // Every level's word sits in one cell, so the meter keeps its length whichever
                // is showing.
                stack(class = "auth-strength__level") {
                    {LEVELS
                        .iter()
                        .map(|&(id, word)| {
                            view! {
                                text(
                                    class = "auth-strength__word",
                                    attr:data-on = move || {
                                        let typed = password.with(|text| !text.is_empty());
                                        (typed && level() == id).then(|| "true".to_owned())
                                    }
                                ) {{word}}
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
            box(class = "auth-strength__rules") {
                {RULES
                    .iter()
                    .map(|(rule, met)| {
                        let met = *met;
                        let done = move || password.with(|text| met(text));
                        view! {
                            row(
                                class = "auth-strength__rule",
                                attr:data-met = move || done().then(|| "true".to_owned())
                            ) {
                                Lucide(
                                    icon = Signal::derive_local(move || {
                                        if done() { lucide::CIRCLE_CHECK } else { lucide::CIRCLE }
                                    }),
                                    size = IconSize::Sm
                                )
                                text {{*rule}}
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
        }
    }
}
