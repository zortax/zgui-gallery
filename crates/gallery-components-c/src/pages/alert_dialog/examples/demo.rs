use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AlertDialogDemo() -> impl IntoView {
    let toasts = use_toaster();

    view! {
        AlertDialog {
            AlertDialogTrigger(variant = ButtonVariant::Destructive, class = "alert-demo-trigger") {
                Lucide(icon = lucide::TRASH_2)
                "Delete account"
            }
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle {"Are you absolutely sure?"}
                    AlertDialogDescription {
                        "This action cannot be undone. This will permanently delete your account \
                         and remove your data from our servers."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel {"Cancel"}
                    AlertDialogAction(
                        variant = ButtonVariant::Destructive,
                        on:click = move |_| {
                            if let Some(toasts) = toasts {
                                toasts.push(
                                    Toast::new("Account scheduled for deletion")
                                        .description("You have 30 days to change your mind."),
                                );
                            }
                        }
                    ) {
                        "Yes, delete my account"
                    }
                }
            }
        }
    }
}
