use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn MenuCheckboxes() -> impl IntoView {
    let email = RwSignal::new_local(true);
    let last_change = RwSignal::new_local(String::from("no changes yet"));
    let log = move |column: &'static str| {
        UnsyncCallback::new(move |on: bool| last_change.set(format!("{column}: {on}")))
    };

    view! {
        row(class = "doc-row") {
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Outline,
                    class = "menu-check-trigger"
                ) {
                    "Columns"
                }
                DropdownMenuContent {
                    MenuLabel {"Visible columns"}
                    MenuSeparator()
                    // Controlled: the caller holds the value in a signal.
                    MenuCheckboxItem(
                        checked = email,
                        on_change = log("Email"),
                        close_on_select = false
                    ) {
                        "Email"
                    }
                    // Uncontrolled: the item holds its own value, from default_checked.
                    MenuCheckboxItem(
                        default_checked = true,
                        on_change = log("Amount"),
                        close_on_select = false
                    ) {
                        "Amount"
                    }
                    MenuCheckboxItem(on_change = log("Status"), close_on_select = false) {
                        "Status"
                    }
                    MenuCheckboxItem(default_checked = true, disabled = true) {
                        "Invoice (required)"
                    }
                }
            }
            Badge(variant = BadgeVariant::Outline) {{move || last_change.get()}}
        }
    }
}
