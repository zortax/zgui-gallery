use zgui::prelude::*;
use zgui::{component, view};

#[component]
pub fn InlineRuns() -> impl IntoView {
    install_stylesheet("example-typography-inline", include_str!("inline.css"));

    // In a block container (`box`), adjacent inline children form one paragraph and share
    // lines, so differently styled runs wrap together like one sentence.
    view! {
        box(class = "inline") {
            text {"A paragraph is "}
            text(class = "inline--strong") {"one run of inline content"}
            text {", so every run wraps with the others. Runs can be "}
            text(class = "inline--em") {"italic"}
            text {", "}
            text(class = "inline--code") {"monospaced"}
            text {", "}
            text(class = "inline--mark") {"highlighted"}
            text {", "}
            text(class = "inline--underline") {"underlined"}
            text {", "}
            text(class = "inline--strike") {"struck through"}
            text {" or set in "}
            text(class = "inline--caps") {"spaced capitals"}
            text {". Footnotes ride above the line"}
            text(class = "inline--sup") {"1"}
            text {", and numbers can be "}
            text(class = "inline--tabular") {"1,111.11"}
            text {" tabular. A "}
            text(class = "inline--link") {"link-coloured run"}
            text {" needs nothing but a class."}
        }
    }
}
