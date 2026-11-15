use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::actions::Action;
use super::state::{RootPick, Runner};

/// The calculator's row, at the top of the root results. It is always there: until what is
/// typed is a sum or a conversion it holds a quiet hint, and the answer card, or the reason a
/// calculation has no answer, takes the hint's place in the same cell, so the results under
/// it never move.
#[component]
pub fn AnswerRow(runner: Runner) -> impl IntoView {
    let answer = move || runner.answer.get();
    // The card keeps its last answer while it fades out.
    let last =
        Memo::new(move |prev: Option<&Option<_>>| answer().or_else(|| prev.cloned().flatten()));
    let part = move |f: fn(&super::calc::Answer) -> String| {
        move || last.with(|a| a.as_ref().map(f).unwrap_or_default())
    };
    let live = move || answer().is_some();
    let problem = move || runner.problem.get();
    // The reason stays while it fades out, as the card's answer does.
    let reason = Memo::new(move |prev: Option<&String>| {
        problem().unwrap_or_else(|| prev.cloned().unwrap_or_default())
    });
    let selected = move || live() && runner.root_pick.get() == Some(RootPick::Answer);
    let flag = |on: bool| Some(on.to_string());

    view! {
        stack(class = "launcher-answer") {
            row(class = "launcher-answer__idle", attr:data-shown = move || flag(!live() && problem().is_none())) {
                Lucide(icon = lucide::CALCULATOR, size = IconSize::Sm)
                text {"Type a sum or a conversion, like "}
                text(class = "launcher-answer__sample") {"12*7+3"}
                text {" or "}
                text(class = "launcher-answer__sample") {"5 km in miles"}
            }
            row(
                class = "launcher-answer__idle launcher-answer__problem",
                attr:data-shown = move || flag(problem().is_some()),
                a11y:live = zgui::vocab::Live::Polite
            ) {
                Lucide(icon = lucide::CIRCLE_ALERT, size = IconSize::Sm)
                text {{move || reason.get()}}
            }
            row(
                class = "launcher-answer__card",
                node_ref = runner.answer_node,
                attr:data-shown = move || flag(live()),
                attr:data-selected = move || flag(selected()),
                a11y:role = {Role::ListBoxOption},
                a11y:label = move || answer().map(|a| format!("{} equals {}", a.input, a.output)).unwrap_or_default(),
                a11y:selected = selected,
                on:pointer_down = |ev| ev.prevent_default(),
                on:click = move |_| runner.root_pick.set(Some(RootPick::Answer)),
                on:double_click = move |_| runner.run(Action::Primary)
            ) {
                column(class = "launcher-answer__side") {
                    text(class = "launcher-answer__value") {{part(|a| a.input.clone())}}
                    text(class = "launcher-answer__caption") {{part(|a| a.input_caption.clone())}}
                }
                box(class = "launcher-answer__arrow") {
                    Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
                }
                column(class = "launcher-answer__side") {
                    text(class = "launcher-answer__value") {{part(|a| a.output.clone())}}
                    text(class = "launcher-answer__caption") {{part(|a| a.output_caption.clone())}}
                }
                row(class = "launcher-answer__copy") {
                    text {"Copy"}
                    Kbd {"↵"}
                }
            }
        }
    }
}
