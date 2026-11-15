use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

const SIDES: &[(&str, Side)] = &[
    ("Top", Side::Top),
    ("Right", Side::Right),
    ("Bottom", Side::Bottom),
    ("Left", Side::Left),
];

const ALIGNS: &[(&str, Align)] = &[
    ("Bottom start", Align::Start),
    ("Bottom center", Align::Center),
    ("Bottom end", Align::End),
];

#[component]
pub fn PopoverPlacement() -> impl IntoView {
    let sides = SIDES
        .iter()
        .map(|(name, side)| {
            let placement = Placement::new(*side, Align::Center);
            view! { PlacedPopover(name = name, placement = placement) }.into_view()
        })
        .collect::<Vec<_>>();
    let aligns = ALIGNS
        .iter()
        .map(|(name, align)| {
            let placement = Placement::new(Side::Bottom, *align);
            view! { PlacedPopover(name = name, placement = placement) }.into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {{sides}}
            row(class = "doc-row") {{aligns}}
        }
    }
}

#[component]
fn PlacedPopover(name: &'static str, placement: Placement) -> impl IntoView {
    view! {
        Popover {
            PopoverTrigger(
                variant = ButtonVariant::Outline,
                class = format!("popover-place-{}", name.to_lowercase().replace(' ', "-"))
            ) {
                {name}
            }
            PopoverContent(placement = placement, offset = 8.0) {
                PopoverHeader {
                    PopoverTitle {{name}}
                    PopoverDescription {
                        "The panel flips to the other side when there is no room on this one."
                    }
                }
            }
        }
    }
}
