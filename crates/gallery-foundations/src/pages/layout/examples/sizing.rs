use zgui::prelude::*;
use zgui::{component, view};

#[component]
pub fn SizingKeywords() -> impl IntoView {
    install_stylesheet("example-layout-sizing", include_str!("sizing.css"));

    view! {
        column(class = "sizing") {
            column(class = "sizing__rows") {
                row(class = "sizing__row") {
                    text(class = "sizing__label") {"width: min-content"}
                    box(class = "sizing__box sizing__min") {"The longest word decides"}
                }
                row(class = "sizing__row") {
                    text(class = "sizing__label") {"width: max-content"}
                    box(class = "sizing__box sizing__max") {"As wide as the text wants"}
                }
                row(class = "sizing__row") {
                    text(class = "sizing__label") {"width: fit-content"}
                    box(class = "sizing__box sizing__fit") {
                        "Max-content, capped at the space there is"
                    }
                }
                row(class = "sizing__row") {
                    text(class = "sizing__label") {"width: calc(100% - 120px)"}
                    box(class = "sizing__box sizing__calc") {"Fills all but 120px"}
                }
            }
            row(class = "sizing__ratios") {
                column(class = "sizing__ratio") {
                    box(class = "sizing__frame sizing__frame--square")
                    text(class = "sizing__label") {"1 / 1"}
                }
                column(class = "sizing__ratio") {
                    box(class = "sizing__frame sizing__frame--photo")
                    text(class = "sizing__label") {"4 / 3"}
                }
                column(class = "sizing__ratio") {
                    box(class = "sizing__frame sizing__frame--wide")
                    text(class = "sizing__label") {"16 / 9"}
                }
            }
        }
    }
}
