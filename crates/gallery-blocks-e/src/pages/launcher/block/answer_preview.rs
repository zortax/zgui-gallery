use zgui::prelude::*;
use zgui::{component, view};

use super::calc::Answer;
use super::latch::latch;
use super::meta_row::meta_rows;
use super::state::{Current, Runner};

fn answer(current: &Current) -> Option<Answer> {
    match current {
        Current::Answer(answer) => Some(answer.clone()),
        _ => None,
    }
}

/// The calculator's answer, large, with the question and other ways of writing it.
#[component]
pub fn AnswerPreview(runner: Runner) -> impl IntoView {
    let pick = latch(runner.current, answer);
    let part = move |f: fn(&Answer) -> String| {
        move || pick.with(|a| a.as_ref().map(f).unwrap_or_default())
    };
    let also = move || {
        meta_rows(
            pick.with(|a| a.as_ref().map(|a| a.also.clone()).unwrap_or_default()),
            true,
        )
    };

    let shown = move || Some(runner.current.with(answer).is_some().to_string());

    view! {
        column(class = "launcher-pv", attr:data-shown = shown) {
            column(class = "launcher-pv__result") {
                text(class = "launcher-pv__big") {{part(|a| a.output.clone())}}
                text(class = "launcher-pv__subtitle") {{part(|a| a.output_caption.clone())}}
            }
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Question"}
                box(class = "launcher-pv__code") {
                    text {{part(|a| a.input.clone())}}
                }
            }
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Also"}
                {move || also()}
            }
        }
    }
}
