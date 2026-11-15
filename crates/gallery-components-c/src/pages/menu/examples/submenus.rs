use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

#[component]
pub fn MenuSubmenus() -> impl IntoView {
    let share_open = RwSignal::new_local(false);

    view! {
        row(class = "doc-row") {
            DropdownMenu {
                DropdownMenuTrigger(variant = ButtonVariant::Outline, class = "menu-sub-trigger") {
                    "Export"
                }
                DropdownMenuContent {
                    MenuSub {
                        MenuSubTrigger(class = "menu-sub-doc") {"Document"}
                        MenuSubContent {
                            MenuItem {"PDF"}
                            MenuItem {"Word (.docx)"}
                            // Submenus nest as deep as needed.
                            MenuSub {
                                MenuSubTrigger(class = "menu-sub-image") {"Image"}
                                MenuSubContent {
                                    MenuItem {"PNG"}
                                    MenuItem {"JPEG"}
                                    MenuItem {"SVG"}
                                }
                            }
                        }
                    }
                    // A controlled submenu that opens to the left.
                    MenuSub(open = share_open) {
                        MenuSubTrigger {"Share"}
                        MenuSubContent(placement = Placement::new(Side::Left, Align::Start)) {
                            MenuItem {"Copy link"}
                            MenuItem {"Email"}
                        }
                    }
                    MenuSub {
                        MenuSubTrigger(disabled = true) {"Publish (no access)"}
                        MenuSubContent {
                            MenuItem {"Web"}
                        }
                    }
                }
            }
            Badge(variant = BadgeVariant::Secondary) {
                {move || if share_open.get() { "Share: open" } else { "Share: closed" }}
            }
        }
    }
}
