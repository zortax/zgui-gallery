use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

#[component]
pub fn DropdownMenuRowActions() -> impl IntoView {
    install_stylesheet("example-dropdown-row", include_str!("row_actions.css"));
    let toasts = use_toaster();
    let copy_id = UnsyncCallback::new(move |()| {
        if let Some(clipboard) = try_use_clipboard() {
            clipboard.set_text(ClipboardKind::Standard, "pi_3Mtw4bL");
        }
        if let Some(toasts) = toasts {
            toasts.push(Toast::new("Payment ID copied").kind(ToastKind::Success));
        }
    });

    view! {
        row(class = "dropdown-row") {
            column(class = "dropdown-row__body") {
                text(class = "dropdown-row__amount") {"$316.00"}
                text(class = "dropdown-row__email") {"ken99@example.com"}
            }
            Badge(variant = BadgeVariant::Success) {"Paid"}
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    class = "dropdown-row-trigger",
                    a11y:label = "Open actions"
                ) {
                    Lucide(icon = lucide::ELLIPSIS)
                }
                DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                    MenuLabel {"Actions"}
                    MenuItem(on_select = copy_id) {
                        Lucide(icon = lucide::COPY)
                        "Copy payment ID"
                    }
                    MenuSeparator()
                    MenuItem {
                        Lucide(icon = lucide::USER)
                        "View customer"
                    }
                    MenuItem {
                        Lucide(icon = lucide::CREDIT_CARD)
                        "View payment details"
                    }
                    MenuSeparator()
                    MenuItem(destructive = true) {
                        Lucide(icon = lucide::ROTATE_CCW)
                        "Refund"
                    }
                }
            }
        }
    }
}
