use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SheetSides() -> impl IntoView {
    install_stylesheet("example-sheet", include_str!("sheet.css"));
    let sides = SheetSide::ALL
        .iter()
        .map(|side| view! { SideSheet(side = *side) }.into_view())
        .collect::<Vec<_>>();

    view! { box(class = "doc-grid-2") {{sides}} }
}

#[component]
fn SideSheet(side: SheetSide) -> impl IntoView {
    let label = match side {
        SheetSide::Top => "Top",
        SheetSide::Right => "Right",
        SheetSide::Bottom => "Bottom",
        SheetSide::Left => "Left",
    };

    view! {
        Sheet {
            SheetTrigger(
                variant = ButtonVariant::Outline,
                class = format!("sheet-side-{}", side.name())
            ) {
                {label}
            }
            SheetContent(side = side) {
                SheetHeader {
                    SheetTitle {{format!("{label} sheet")}}
                    SheetDescription {
                        {format!("Slides in from the {} edge of the window.", side.name())}
                    }
                }
                column(class = "sheet-body") {
                    text(class = "sheet-text") {
                        "Top and bottom sheets take the window's width and their content's \
                         height; side sheets take three quarters of the width, up to 384 px."
                    }
                }
                SheetFooter(class = "sheet-footer-row") {
                    SheetClose(variant = ButtonVariant::Outline) {"Cancel"}
                    SheetClose(variant = ButtonVariant::Default) {"Save"}
                }
            }
        }
    }
}
