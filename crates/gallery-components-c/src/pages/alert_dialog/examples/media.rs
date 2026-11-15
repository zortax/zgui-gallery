use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AlertDialogWithMedia() -> impl IntoView {
    view! {
        AlertDialog {
            AlertDialogTrigger(variant = ButtonVariant::Outline, class = "alert-media-trigger") {
                Lucide(icon = lucide::LOG_OUT)
                "Sign out everywhere"
            }
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogMedia { Lucide(icon = lucide::TRIANGLE_ALERT) }
                    AlertDialogTitle {"Sign out of all devices?"}
                    AlertDialogDescription {
                        "You will be signed out on 4 devices, including this one. Unsaved \
                         drafts on those devices are kept."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel {"Cancel"}
                    AlertDialogAction(variant = ButtonVariant::Destructive) {"Sign out"}
                }
            }
        }
    }
}
