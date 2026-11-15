use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

const SIDES: &[(&str, Side)] = &[
    ("Left", Side::Left),
    ("Top", Side::Top),
    ("Bottom", Side::Bottom),
    ("Right", Side::Right),
];

#[component]
pub fn TooltipSides() -> impl IntoView {
    let tips = SIDES
        .iter()
        .map(|(name, side)| {
            let placement = Placement::new(*side, Align::Center);
            view! {
                Tooltip {
                    TooltipTrigger(class = format!("tooltip-side-{}", name.to_lowercase())) {
                        Button(variant = ButtonVariant::Outline) {{*name}}
                    }
                    TooltipContent(placement = placement) {"Add to library"}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { row(class = "doc-row") {{tips}} }
}
