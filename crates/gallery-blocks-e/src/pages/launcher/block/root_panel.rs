use zgui::prelude::*;
use zgui::{component, view};

use super::answer_row::AnswerRowProps;
use super::result_list::ResultListProps;
use super::state::Runner;

/// The root search: the calculator's row, then the grouped results.
#[component]
pub fn RootPanel(runner: Runner) -> impl IntoView {
    view! {
        column(class = "launcher-root") {
            AnswerRow(runner = runner)
            ResultList(runner = runner)
        }
    }
}
