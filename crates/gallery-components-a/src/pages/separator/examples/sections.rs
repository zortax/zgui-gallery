use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("sections.css");

#[component]
pub fn SeparatorSections() -> impl IntoView {
    install_stylesheet("example-separator-sections", CSS);

    view! {
        column(class = "receipt") {
            row(class = "receipt__line") { text {"Pro plan × 3 seats"} text {"$72.00"} }
            row(class = "receipt__line") { text {"Extra storage, 50 GB"} text {"$10.00"} }
            Separator()
            row(class = "receipt__line receipt__muted") { text {"Subtotal"} text {"$82.00"} }
            row(class = "receipt__line receipt__muted") { text {"VAT 19%"} text {"$15.58"} }
            // A rule that carries meaning – the total follows – is announced, so it is
            // not decorative.
            Separator(decorative = false)
            row(class = "receipt__line receipt__total") { text {"Total due"} text {"$97.58"} }
        }
    }
}
