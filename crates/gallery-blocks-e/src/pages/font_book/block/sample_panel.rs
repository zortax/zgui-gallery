use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;

/// The sample text at the chosen size, wrapping inside a region that scrolls. However large
/// the size or long the text, only the region's content changes; the region keeps its size.
#[component]
pub fn SamplePanel(book: Book) -> impl IntoView {
    let text = move || {
        let sample = book.sample.get();
        if sample.trim().is_empty() {
            book.spec().name.to_owned()
        } else {
            sample
        }
    };

    view! {
        // `overflow-y: scroll`: the gutter is there from the start, so the text's measure is
        // the same whether it overflows or not.
        box(class = "fb-sample") {
            box(class = "fb-sample__text fb-face fb-sized") {{move || text()}}
        }
    }
}
