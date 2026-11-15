use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const ROWS: &[(&str, &str)] = &[
    ("Deploy finished", "2 minutes ago"),
    ("New comment on #42", "5 minutes ago"),
    ("Build cache warmed", "12 minutes ago"),
    ("Weekly report ready", "1 hour ago"),
];

#[component]
pub fn KeyframeEntrance() -> impl IntoView {
    install_stylesheet("example-motion-keyframes", include_str!("keyframes.css"));
    // Each replay gives the rows new keys, so they are built again and their keyframes restart.
    // A transition could not do this: a new element has no previous style to start from.
    let round = RwSignal::new(0_u32);

    view! {
        row(class = "keyframes") {
            column(class = "keyframes__feed") {
                for item in move || {
                    let round = round.get();
                    (0..ROWS.len()).map(|index| (round, index)).collect::<Vec<_>>()
                }, key = |item: &(u32, usize)| *item {
                    row(class = "keyframes__row", var:--i = Some(item.1.to_string())) {
                        box(class = "keyframes__dot")
                        column(class = "keyframes__text") {
                            text(class = "keyframes__title") {{ROWS[item.1].0}}
                            text(class = "keyframes__time") {{ROWS[item.1].1}}
                        }
                    }
                }
            }
            column(class = "keyframes__side") {
                box(class = "keyframes__bell") {
                    Lucide(icon = lucide::BELL, size = IconSize::Lg)
                    box(class = "keyframes__ping")
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| round.update(|n| *n += 1)
                ) {
                    Lucide(icon = lucide::ROTATE_CCW)
                    "Replay"
                }
            }
        }
    }
}
