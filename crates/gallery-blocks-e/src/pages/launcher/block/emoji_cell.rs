use zgui::prelude::*;
use zgui::{component, view};

use super::actions::Action;
use super::emoji::glyph;
use super::emoji_data::EMOJIS;
use super::latch::hold;
use super::state::Runner;

/// One emoji in the grid: a fixed cell, placed with `translate`, filled when selected.
#[component]
pub fn EmojiCell(runner: Runner, index: usize) -> impl IntoView {
    let emoji = &EMOJIS[index];
    let slot = move || runner.emoji_layout.with(|l| l.cells[index]);
    let at = hold(slot, (0.0, 0.0));
    let transform = move || {
        let (x, y) = at();
        Some(format!("translate({x}px, {y}px)"))
    };
    let selected = move || runner.emoji_pick.get() == Some(index);
    let shown = move || glyph(index, runner.tone.get());

    view! {
        box(
            class = "launcher-cell",
            node_ref = runner.cell_nodes.with_value(|n| n[index]),
            style:transform = transform,
            attr:data-hidden = move || Some(slot().is_none().to_string()),
            attr:data-selected = move || Some(selected().to_string()),
            a11y:role = {Role::GridCell},
            a11y:label = emoji.name,
            a11y:selected = selected,
            on:pointer_down = |ev| ev.prevent_default(),
            on:click = move |_| runner.emoji_pick.set(Some(index)),
            on:double_click = move |_| {
                runner.emoji_pick.set(Some(index));
                runner.run(Action::Primary);
            }
        ) {
            text(class = "launcher-cell__glyph") {{move || shown()}}
        }
    }
}
