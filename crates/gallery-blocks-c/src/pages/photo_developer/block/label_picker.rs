use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::darkroom::Darkroom;
use super::marks::ColorLabel;

/// The five colour labels as swatches. Pressing the photo's own label takes it off again.
#[component]
pub fn LabelPicker(room: Darkroom) -> impl IntoView {
    let label = move || room.marks_of(room.current.get()).label;
    let swatches = ColorLabel::ALL
        .into_iter()
        .map(|color| {
            let tip = match color.shortcut() {
                Some(key) => format!("{} label ({key})", color.name()),
                None => format!("{} label", color.name()),
            };
            view! {
                Tooltip {
                    TooltipTrigger {
                        control(
                            class = "pd-label",
                            tabindex = Focus::Sequential,
                            attr:data-color = color.key(),
                            attr:data-on = move || (label() == Some(color)).then(|| "true".to_owned()),
                            a11y:role = {Role::CheckBox},
                            a11y:label = format!("{} label", color.name()),
                            a11y:toggled_on = move || label() == Some(color),
                            on:click = move |_| room.toggle_label(color)
                        ) {
                            box(class = "pd-label__dot")
                        }
                    }
                    TooltipContent {{tip.clone()}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        row(class = "pd-labels", a11y:label = "Colour label") {
            {swatches}
        }
    }
}
