use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const STEPS: [(&str, &str); 4] = [
    ("Welcome", "Set up your workspace in four steps."),
    (
        "Invite your team",
        "Collaborators see changes as they happen.",
    ),
    ("Connect a repository", "Deploy on every push to main."),
    ("You're all set", "Open the dashboard to get started."),
];

#[component]
pub fn CarouselControlled() -> impl IntoView {
    install_stylesheet(
        "example-carousel-controlled",
        include_str!("controlled.css"),
    );
    // The showing slide, written by the carousel and by the buttons below it.
    let index = RwSignal::new_local(0_usize);

    view! {
        column(class = "carousel-controlled") {
            // wrap = true: Next on the last slide goes back to the first.
            Carousel(
                index = index,
                wrap = true,
                label = "Onboarding",
                class = "carousel-controlled__strip"
            ) {
                CarouselContent {
                    {STEPS
                        .into_iter()
                        .map(|(title, text)| view! {
                            CarouselItem {
                                Card(class = "carousel-controlled__slide") {
                                    text(class = "carousel-controlled__title") {{title}}
                                    text(class = "carousel-controlled__text") {{text}}
                                }
                            }
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
            }
            row(class = "carousel-controlled__nav") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    a11y:label = "Previous step",
                    on:click = move |_| index.update(|i| *i = (*i + STEPS.len() - 1) % STEPS.len())
                ) { Lucide(icon = lucide::CHEVRON_LEFT) }
                row(class = "carousel-controlled__dots") {
                    {(0..STEPS.len())
                        .map(|at| view! {
                            box(
                                class = "carousel-controlled__dot",
                                attr:data-active = move || {
                                    (index.get() == at).then(|| "true".to_owned())
                                }
                            )
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    a11y:label = "Next step",
                    on:click = move |_| index.update(|i| *i = (*i + 1) % STEPS.len())
                ) { Lucide(icon = lucide::CHEVRON_RIGHT) }
            }
            text(class = "carousel-controlled__count") {{move || {
                format!("Slide {} of {}", index.get() + 1, STEPS.len())
            }}}
        }
    }
}
