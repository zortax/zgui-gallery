use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::data::WATERFALL;

/// The sample once at each waterfall size, one line each. A line too long for the pane ends
/// in an ellipsis, so every row keeps its height whatever is typed.
#[component]
pub fn WaterfallPanel(book: Book) -> impl IntoView {
    let line = move || {
        let sample = book.sample.get();
        if sample.trim().is_empty() {
            book.spec().name.to_owned()
        } else {
            sample
        }
    };

    view! {
        column(class = "fb-waterfall") {
            for size in move || WATERFALL.to_vec(), key = |s: &u16| *s {
                row(class = "fb-waterfall__row", var:--fb-line = format!("{size}px")) {
                    text(class = "fb-waterfall__size") {{format!("{size}")}}
                    box(class = "fb-waterfall__line fb-face") {{move || line()}}
                }
            }
        }
    }
}
