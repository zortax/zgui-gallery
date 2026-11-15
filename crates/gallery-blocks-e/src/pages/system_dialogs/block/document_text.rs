use zgui::prelude::*;
use zgui::{component, view};

use super::data::{CARET_LINE, TEXT};

/// The current document's Markdown, one line per row, with headings and list markers set off
/// as a writing app shows them. It is the backdrop the dialogs dim, so it takes no input.
#[component]
pub fn DocumentText() -> impl IntoView {
    let kind = |line: &str| {
        if line.starts_with("# ") {
            "title"
        } else if line.starts_with("## ") {
            "heading"
        } else if line.starts_with("- ") || line.starts_with(|c: char| c.is_ascii_digit()) {
            "item"
        } else if line.is_empty() {
            "blank"
        } else {
            "body"
        }
    };

    view! {
        column(class = "sd-text") {
            for index in move || (0..TEXT.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                row(class = "sd-text__line", attr:data-kind = kind(TEXT[index])) {
                    text(class = "sd-text__number") {{(index + 1).to_string()}}
                    text(class = "sd-text__content") {{TEXT[index].replace("**", "")}}
                    if move || index == CARET_LINE {
                        box(class = "sd-text__caret") {}
                    } else {}
                }
            }
        }
    }
}
