use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

#[component]
pub fn ButtonGroupDemo() -> impl IntoView {
    view! {
        ButtonGroup(a11y:label = "Message actions") {
            ButtonGroup {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Go back"
                ) {
                    Lucide(icon = lucide::ARROW_LEFT)
                }
            }
            ButtonGroup {
                Button(variant = ButtonVariant::Outline) {"Archive"}
                Button(variant = ButtonVariant::Outline) {"Report"}
            }
            ButtonGroup {
                Button(variant = ButtonVariant::Outline) {"Snooze"}
                DropdownMenu {
                    DropdownMenuTrigger(variant = ButtonVariant::Outline, size = ButtonSize::Icon) {
                        Lucide(icon = lucide::ELLIPSIS, label = "More options")
                    }
                    DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                        MenuGroup {
                            MenuItem { Lucide(icon = lucide::MAIL_CHECK) "Mark as read" }
                            MenuItem { Lucide(icon = lucide::ARCHIVE) "Archive" }
                        }
                        MenuSeparator()
                        MenuGroup {
                            MenuItem { Lucide(icon = lucide::CLOCK) "Snooze" }
                            MenuItem { Lucide(icon = lucide::CALENDAR_PLUS) "Add to calendar" }
                            MenuItem { Lucide(icon = lucide::LIST_FILTER) "Add to list" }
                        }
                        MenuSeparator()
                        MenuGroup {
                            MenuItem(destructive = true) { Lucide(icon = lucide::TRASH_2) "Trash" }
                        }
                    }
                }
            }
        }
    }
}
