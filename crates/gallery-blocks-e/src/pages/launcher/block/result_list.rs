use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::Section;
use super::heading::HeadingProps;
use super::result_row::ResultRowProps;
use super::results::ROWS;
use super::state::Runner;

/// The root results, grouped into sections under their headings.
///
/// Every row and heading is mounted once and placed with `translateY` at the place the layout
/// gives it, so typing slides rows up into the gaps that the ones it hides leave, and they
/// fade where they were. The region scrolls with `overflow-y: scroll`: its gutter is there
/// before the results overflow, so a short list is as wide as a long one.
#[component]
pub fn ResultList(runner: Runner) -> impl IntoView {
    let height = move || Some(format!("{}px", runner.layout.with(|l| l.height)));
    let empty = move || runner.layout.with(|l| l.order.is_empty());
    let calculated =
        move || runner.answer.with(Option::is_some) || runner.problem.with(Option::is_some);
    let title = move || {
        if calculated() {
            "No other results".to_owned()
        } else {
            format!("No results for “{}”", runner.query.get().trim())
        }
    };
    let hint = move || match (runner.answer.with(Option::is_some), calculated()) {
        (true, _) => "Enter copies the answer.",
        (_, true) => "Check the sum or its units.",
        _ => "Try fewer letters, or a colon for the emoji.",
    };

    view! {
        box(class = "launcher-list") {
            box(
                class = "launcher-list__scroll",
                node_ref = runner.root_scroll,
                a11y:role = {Role::ListBox},
                a11y:label = "Results"
            ) {
                box(class = "launcher-list__rows", style:height = height) {
                    for at in move || (0..Section::ALL.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                        Heading(title = Section::ALL[at].title(), place = Signal::derive_local(move || runner.layout.with(|l| l.heads[at])))
                    }
                    for index in move || (0..ROWS).collect::<Vec<_>>(), key = |i: &usize| *i {
                        ResultRow(runner = runner, index = index)
                    }
                }
            }
            column(class = "launcher-empty", attr:data-shown = move || Some(empty().to_string())) {
                Lucide(icon = lucide::SEARCH_X)
                text(class = "launcher-empty__title") {{move || title()}}
                text(class = "launcher-empty__hint") {{move || hint()}}
            }
        }
    }
}
