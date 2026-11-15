use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DrawerDirections() -> impl IntoView {
    let drawers = SheetSide::ALL
        .iter()
        .map(|side| view! { EdgeDrawer(direction = *side) }.into_view())
        .collect::<Vec<_>>();

    view! { row(class = "doc-row") {{drawers}} }
}

#[component]
fn EdgeDrawer(direction: SheetSide) -> impl IntoView {
    let name = direction.name();
    let label = match direction {
        SheetSide::Top => "Top",
        SheetSide::Right => "Right",
        SheetSide::Bottom => "Bottom",
        SheetSide::Left => "Left",
    };
    let shape = match direction {
        SheetSide::Top | SheetSide::Bottom => {
            "Runs the width of the window, with rounded inner corners and a centred heading."
        }
        SheetSide::Left | SheetSide::Right => "Runs the height of the window, shaped like a sheet.",
    };

    view! {
        Drawer {
            DrawerTrigger(variant = ButtonVariant::Outline, class = format!("drawer-dir-{name}")) {
                {label}
            }
            DrawerContent(direction = direction) {
                DrawerHeader {
                    DrawerTitle {{format!("From the {name}")}}
                    DrawerDescription {{shape}}
                }
                DrawerFooter {
                    DrawerClose(variant = ButtonVariant::Outline) {"Close"}
                }
            }
        }
    }
}
