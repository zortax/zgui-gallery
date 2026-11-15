use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;

/// Amounts whose digits differ in width in most proportional designs.
const AMOUNTS: [&str; 3] = ["1,111.11", "8,048.90", "4,710.07"];

/// The same amounts with proportional and with tabular figures, right-aligned, so whether
/// the family's figures line up in a column shows at a glance.
#[component]
pub fn FiguresCard(book: Book) -> impl IntoView {
    let verdict = move || {
        let spec = book.spec();
        if spec.mono {
            "Monospaced: every figure is one width."
        } else if spec.features.contains(&"tnum") {
            "Has tnum: tabular figures line up."
        } else {
            "No tnum: figures keep their own widths."
        }
    };
    let figures = |class: &'static str, title: &'static str| {
        view! {
            column(class = format!("fb-figures__column {class}")) {
                text(class = "fb-figures__label") {{title}}
                {AMOUNTS.iter().map(|amount| view! { box(class = "fb-figures__amount fb-face") {{*amount}} }.into_view()).collect::<Vec<_>>()}
            }
        }
        .into_view()
    };

    view! {
        column(class = "fb-info__card fb-figures") {
            text(class = "fb-info__title") {"Figures"}
            row(class = "fb-figures__columns") {
                {figures("fb-figures__column--proportional", "Proportional")}
                {figures("fb-figures__column--tabular", "Tabular")}
            }
            text(class = "fb-figures__verdict") {{move || verdict()}}
        }
    }
}
