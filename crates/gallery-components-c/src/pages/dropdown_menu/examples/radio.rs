use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DropdownMenuRadio() -> impl IntoView {
    let position = RwSignal::new_local("bottom".to_owned());

    view! {
        row(class = "doc-row") {
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Outline,
                    class = "dropdown-radio-trigger"
                ) {
                    "Panel position"
                }
                DropdownMenuContent {
                    MenuLabel {"Panel Position"}
                    MenuSeparator()
                    MenuRadioGroup(value = position, label = "Panel position") {
                        MenuRadioItem(value = "top") {"Top"}
                        MenuRadioItem(value = "bottom") {"Bottom"}
                        MenuRadioItem(value = "right") {"Right"}
                    }
                }
            }
            Badge(variant = BadgeVariant::Secondary) {{move || position.get()}}
        }
    }
}
