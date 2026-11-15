use zgui::prelude::*;
use zgui::{component, view};

use super::lab::Lab;
use super::paint::Paint;

/// How many chips fit on one line of the strip. The style sheet's grid has as many columns,
/// 3px apart.
const PER_LINE: usize = 7;

/// One recent colour; pressing it makes it the colour being edited. The chip is as big as a
/// slot, and a percentage in `translate` is of the chip's own size, so its place is counted in
/// chips plus the gap between them, whatever width the strip has.
#[component]
pub fn RecentChip(lab: Lab, paint: Paint) -> impl IntoView {
    let hex = paint.to_hex();
    let at = move || {
        let index = lab
            .recent
            .with(|recent| recent.iter().position(|p| p.same(paint)))
            .unwrap_or(0);
        let (column, line) = (index % PER_LINE, index / PER_LINE);
        Some(format!(
            "translate(calc({column} * (100% + 3px)), calc({line} * (100% + 3px)))"
        ))
    };
    let current = move || lab.paint.get().same(paint);

    view! {
        control(
            class = "lab-recent__chip",
            tabindex = Focus::Sequential,
            style:transform = at,
            style:background-color = Some(paint.css()),
            attr:data-current = move || current().then(|| "true".to_owned()),
            a11y:role = {Role::Button},
            a11y:label = format!("Use {hex}"),
            on:click = move |_| lab.pick(paint)
        )
    }
}
