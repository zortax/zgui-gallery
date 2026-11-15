use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

#[component]
pub fn Positioning() -> impl IntoView {
    install_stylesheet(
        "example-layout-positioning",
        include_str!("positioning.css"),
    );

    view! {
        row(class = "positions") {
            // `position: relative` anchors absolutely positioned children without moving itself.
            box(class = "positions__avatar") {
                Lucide(icon = lucide::USER, size = IconSize::Xl)
                box(class = "positions__badge") {"3"}
                box(class = "positions__status")
            }
            box(class = "positions__card") {
                text(class = "positions__title") {"Ribbon"}
                text(class = "positions__body") {"An absolute child pinned to the corner, rotated."}
                box(class = "positions__ribbon") {"NEW"}
            }
            box(class = "positions__card positions__card--layers") {
                box(class = "positions__layer positions__layer--a") {"z-index 1"}
                box(class = "positions__layer positions__layer--b") {"z-index 3"}
                box(class = "positions__layer positions__layer--c") {"z-index 2"}
            }
        }
    }
}
