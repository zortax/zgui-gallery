use zgui::prelude::*;
use zgui::{component, view};

use super::keymap::Keymap;
use super::layout::Cap;

/// One key. Its place in the grid comes from the layout; what it looks like comes from four
/// attributes the style sheet reads: `data-down` while it is held, `data-held` for a modifier
/// of the layer shown, `data-cat` for the category of what it runs in that layer, and
/// `data-prefix` when it begins two-stroke keybindings there.
#[component]
pub fn Keycap(keymap: Keymap, cap: &'static Cap) -> impl IntoView {
    let code = cap.code;
    let flag = |on: bool| on.then(|| "true".to_owned());
    let tint = move || keymap.tints.with(|t| t.get(code).copied());
    let column = format!("{} / span {}", cap.x + 1, cap.w);
    // The function row is the first track and the main block starts after the gap below it.
    let row = if cap.row == 0 { 1 } else { cap.row + 2 }.to_string();
    let kind = if !cap.modifier.is_empty() {
        "modifier"
    } else if cap.w > 4 {
        "named"
    } else if cap.label.chars().count() > 3 {
        // PrtSc, Home, PgDn: a name on a one-unit key.
        "short"
    } else {
        "legend"
    };

    view! {
        box(
            class = "keymap-key",
            style:grid-column = {Some(column)},
            style:grid-row = {Some(row)},
            attr:data-kind = {Some(kind.to_owned())},
            attr:data-down = move || flag(keymap.pressed.with(|p| p.contains(&code))),
            attr:data-held = move || flag(!cap.modifier.is_empty() && keymap.layer().contains(cap.modifier)),
            attr:data-cat = move || tint().and_then(|t| t.category).map(|c| c.slug().to_owned()),
            attr:data-prefix = move || flag(tint().is_some_and(|t| t.prefix)),
            attr:data-inspected = move || flag(keymap.inspected.get() == Some(code)),
            a11y:label = {cap.label},
            on:pointer_enter = move |_| keymap.inspected.set(Some(code)),
            on:click = move |_| keymap.press_cap(cap)
        ) {
            box(class = "keymap-key__face") {
                text(class = "keymap-key__upper") {{cap.upper}}
                text(class = "keymap-key__label") {{cap.label}}
            }
        }
    }
}
