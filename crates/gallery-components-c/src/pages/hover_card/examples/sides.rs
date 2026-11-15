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
pub fn HoverCardSides() -> impl IntoView {
    install_stylesheet("example-hover-card", include_str!("hover.css"));
    let cards = SIDES
        .iter()
        .map(|(name, side)| {
            let placement = Placement::new(*side, Align::Center);
            let class = format!("hover-link hover-side-{}", name.to_lowercase());
            view! {
                HoverCard(delay = core::time::Duration::from_millis(200)) {
                    HoverCardTrigger(class = class) {
                        text {{*name}}
                    }
                    HoverCardContent(placement = placement, offset = 8.0) {
                        text(class = "hover-profile__bio") {
                            {format!("Opened on the {} side.", name.to_lowercase())}
                        }
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { row(class = "doc-row") {{cards}} }
}
