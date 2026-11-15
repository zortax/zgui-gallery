use zgui::prelude::*;
use zgui::{component, view};

#[component]
pub fn LayoutElements() -> impl IntoView {
    install_stylesheet("example-layout-elements", include_str!("elements.css"));

    view! {
        box(class = "els") {
            column(class = "els__cell") {
                text(class = "els__name") {"row"}
                // A horizontal flex container.
                row(class = "els__demo") {
                    box(class = "els__item") {"1"}
                    box(class = "els__item") {"2"}
                    box(class = "els__item") {"3"}
                }
            }
            column(class = "els__cell") {
                text(class = "els__name") {"column"}
                // A vertical flex container.
                column(class = "els__demo") {
                    box(class = "els__item") {"1"}
                    box(class = "els__item") {"2"}
                    box(class = "els__item") {"3"}
                }
            }
            column(class = "els__cell") {
                text(class = "els__name") {"row + spacer"}
                // `spacer` is `flex: 1 1 auto`: it takes the leftover space.
                row(class = "els__demo") {
                    box(class = "els__item") {"1"}
                    spacer()
                    box(class = "els__item") {"2"}
                }
            }
            column(class = "els__cell") {
                text(class = "els__name") {"box"}
                // A block: children stack and fill the width; `gap` does not apply.
                box(class = "els__demo els__demo--block") {
                    box(class = "els__item") {"1"}
                    box(class = "els__item") {"2"}
                }
            }
            column(class = "els__cell") {
                text(class = "els__name") {"stack"}
                // Children over one another, in the order they were written.
                stack(class = "els__demo") {
                    box(class = "els__item") {"back"}
                    box(class = "els__item els__layer--front") {"front"}
                }
            }
            column(class = "els__cell") {
                text(class = "els__name") {"scroll"}
                // `overflow: auto` with a bounded height.
                scroll(class = "els__demo els__scroll") {
                    column(class = "els__scroll-body") {
                        {(1..=12)
                            .map(|n| {
                                view! { box(class = "els__item") {{n.to_string()}} }.into_view()
                            })
                            .collect::<Vec<_>>()}
                    }
                }
            }
        }
    }
}
