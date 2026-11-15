use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Actions that cannot be undone, each behind its own confirmation.
#[component]
pub fn DangerPane() -> impl IntoView {
    let toasts = use_toaster();
    let notify = move |title: &'static str, body: &'static str| {
        if let Some(toasts) = toasts {
            toasts.push(Toast::new(title).description(body));
        }
    };

    view! {
        SettingsGroup(class = "prefs-danger") {
            SettingsGroupLabel {"Danger zone"}
            SettingsGroupDescription {"These actions affect your whole account."}
            column(class = "prefs-danger__box") {
                SettingsItem(
                    label = "Export your data",
                    description = "A zip of your projects, comments and files, emailed to you."
                ) {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = move |_| notify("Export started", "We'll email you a link.")
                    ) {
                        Lucide(icon = lucide::DOWNLOAD, size = IconSize::Sm)
                        text {"Export"}
                    }
                }
                SettingsItem(
                    label = "Transfer ownership",
                    description = "Hand the Acme workspace to another admin."
                ) {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Transfer"}
                }
                SettingsItem(
                    label = "Delete account",
                    description = "Remove your account and everything in it, for good."
                ) {
                    AlertDialog {
                        AlertDialogTrigger(
                            variant = ButtonVariant::Destructive,
                            size = ButtonSize::Sm
                        ) {
                            "Delete account"
                        }
                        AlertDialogContent(size = AlertDialogSize::Sm) {
                            AlertDialogMedia(class = "prefs-danger__media") {
                                Lucide(icon = lucide::TRIANGLE_ALERT)
                            }
                            AlertDialogHeader {
                                AlertDialogTitle {"Delete your account?"}
                                AlertDialogDescription {
                                    "Your projects, comments and files are deleted after 14 days. \
                                     Your teammates keep what they have shared."
                                }
                            }
                            AlertDialogFooter {
                                AlertDialogCancel {"Keep account"}
                                AlertDialogAction(
                                    variant = ButtonVariant::Destructive,
                                    on:click = move |_| notify(
                                        "Account scheduled for deletion",
                                        "You have 14 days to change your mind."
                                    )
                                ) {"Delete account"}
                            }
                        }
                    }
                }
            }
        }
    }
}
