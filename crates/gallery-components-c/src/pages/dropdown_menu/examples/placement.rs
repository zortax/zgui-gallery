use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

const PLACEMENTS: &[(&str, Side, Align)] = &[
    ("Bottom start", Side::Bottom, Align::Start),
    ("Bottom end", Side::Bottom, Align::End),
    ("Top start", Side::Top, Align::Start),
    ("Right start", Side::Right, Align::Start),
];

#[component]
pub fn DropdownMenuPlacement() -> impl IntoView {
    let menus = PLACEMENTS
        .iter()
        .map(|(name, side, align)| {
            let placement = Placement::new(*side, *align);
            let class = format!("dropdown-place-{}", name.to_lowercase().replace(' ', "-"));
            view! {
                DropdownMenu {
                    DropdownMenuTrigger(variant = ButtonVariant::Outline, class = class) {
                        {*name}
                    }
                    DropdownMenuContent(placement = placement, offset = 6.0) {
                        MenuItem {"Rename"}
                        MenuItem {"Duplicate"}
                        MenuItem {"Move to…"}
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { row(class = "doc-row") {{menus}} }
}
