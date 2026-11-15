use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::lab::Lab;
use super::scale::generate;
use super::scale_cell::ScaleCellProps;
use super::tool_button::ToolButtonProps;

/// The generated scale as eleven fixed cells. Pressing a step makes it the colour; the
/// heading reads out the step under the pointer, or the base step.
#[component]
pub fn ScaleStrip(lab: Lab) -> impl IntoView {
    let steps = Memo::new(move |_| generate(lab.ok(), lab.paint.get()));
    let hovered = RwSignal::new_local(None::<usize>);
    let readout = move || {
        let index = hovered.get();
        steps.with(|all| {
            let step = index
                .and_then(|i| all.get(i))
                .or_else(|| all.iter().find(|s| s.base))
                .copied();
            step.map(|s| format!("{:03} · {}", s.name, s.paint.to_hex()))
                .unwrap_or_default()
        })
    };
    let cells = (0..11)
        .map(|index| {
            view! { ScaleCell(lab = lab, steps = steps, index = index, hovered = hovered) }
                .into_view()
        })
        .collect::<Vec<_>>();
    let add = move |_: &mut EventCx<'_, events::Click>| {
        let all = steps.get_untracked();
        lab.add_scale(all.into_iter().map(|s| (s.name, s.paint)).collect());
    };

    view! {
        column(class = "lab-scale") {
            row(class = "lab-scale__head") {
                text(class = "lab-pane-head__title") {"Scale"}
                text(class = "lab-scale__readout") {{move || readout()}}
                spacer()
                ToolButton(
                    icon = lucide::COPY_PLUS,
                    label = "Add the scale to the library",
                    on:click = add
                )
            }
            row(class = "lab-scale__cells", on:pointer_leave = move |_| hovered.set(None)) {
                {cells}
            }
        }
    }
}
