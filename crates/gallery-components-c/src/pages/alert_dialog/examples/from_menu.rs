use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AlertDialogFromMenu() -> impl IntoView {
    let confirm = RwSignal::new_local(false);
    let deleted = RwSignal::new_local(false);

    view! {
        row(class = "doc-row") {
            if move || deleted.get() {
                text {"invoice-0042.pdf was deleted."}
                Button(variant = ButtonVariant::Link, on:click = move |_| deleted.set(false)) {
                    "Restore"
                }
            } else {
                text {"invoice-0042.pdf"}
                DropdownMenu {
                    DropdownMenuTrigger(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "alert-menu-trigger",
                        a11y:label = "File actions"
                    ) {
                        Lucide(icon = lucide::ELLIPSIS)
                    }
                    DropdownMenuContent {
                        MenuItem {"Open"}
                        MenuItem {"Download"}
                        MenuSeparator()
                        // The menu closes first; the alert dialog then takes focus.
                        MenuItem(
                            destructive = true,
                            on_select = UnsyncCallback::new(move |()| confirm.set(true))
                        ) {
                            "Delete…"
                        }
                    }
                }
            }
            AlertDialog(open = confirm) {
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle {"Delete invoice-0042.pdf?"}
                        AlertDialogDescription {"The file moves to the trash for 30 days."}
                    }
                    AlertDialogFooter {
                        AlertDialogCancel {"Cancel"}
                        AlertDialogAction(
                            variant = ButtonVariant::Destructive,
                            on:click = move |_| deleted.set(true)
                        ) {
                            "Delete"
                        }
                    }
                }
            }
        }
    }
}
