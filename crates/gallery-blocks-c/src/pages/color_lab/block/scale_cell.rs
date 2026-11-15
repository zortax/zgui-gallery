use zgui::prelude::*;
use zgui::{component, view};

use super::lab::Lab;
use super::scale::Step;

/// One step: its colour, its number in the ink that reads on it, and a ring on the base.
#[component]
pub fn ScaleCell(
    lab: Lab,
    steps: Memo<Vec<Step>>,
    index: usize,
    hovered: RwSignal<Option<usize>, LocalStorage>,
) -> impl IntoView {
    let step = move || steps.with(|s| s[index]);

    view! {
        control(
            class = "lab-scale__cell",
            tabindex = Focus::Sequential,
            style:background-color = move || Some(step().paint.css()),
            attr:data-base = move || step().base.then(|| "true".to_owned()),
            attr:data-ink = move || Some(if step().light_text { "light" } else { "dark" }.to_owned()),
            a11y:role = {Role::Button},
            a11y:label = move || format!("Step {} {}", step().name, step().paint.to_hex()),
            on:pointer_enter = move |_| hovered.set(Some(index)),
            on:click = move |_| lab.pick(step().paint)
        ) {
            text(class = "lab-scale__name") {{move || step().name.to_string()}}
        }
    }
}
