use zgui::prelude::*;
use zgui::{component, view};

#[component]
pub fn TypeHierarchy() -> impl IntoView {
    install_stylesheet(
        "example-typography-hierarchy",
        include_str!("hierarchy.css"),
    );

    view! {
        column(class = "article") {
            text(class = "article__eyebrow") {"Field notes"}
            text(class = "article__title", a11y:role = Role::Heading, a11y:level = 1_usize) {
                "Setting type with tokens"
            }
            text(class = "article__lead") {
                "Seven sizes, each paired with a line height of the same name, cover a whole \
                 interface: a page title, a section heading, body text and the small print."
            }
            text(class = "article__heading", a11y:role = Role::Heading, a11y:level = 2_usize) {
                "Pair size and leading"
            }
            text(class = "article__body") {
                "Use --zui-type-size-md with --zui-type-leading-md, and so on up the scale. \
                 Sizes are absolute pixels, independent of the spacing base, so larger text does \
                 not also widen every gap."
            }
            row(class = "article__meta") {
                text {"4 min read"}
                text {"·"}
                text {"Updated today"}
            }
        }
    }
}
