use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AlertDialogSizes() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            AlertDialog {
                AlertDialogTrigger(variant = ButtonVariant::Outline, class = "alert-size-default") {
                    "Default"
                }
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle {"Publish this article?"}
                        AlertDialogDescription {
                            "It will be visible to everyone with access to the blog, and \
                             subscribers will get an email right away."
                        }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel {"Not yet"}
                        AlertDialogAction {"Publish"}
                    }
                }
            }
            AlertDialog {
                AlertDialogTrigger(variant = ButtonVariant::Outline, class = "alert-size-sm") {
                    "Small"
                }
                AlertDialogContent(size = AlertDialogSize::Sm) {
                    AlertDialogHeader {
                        AlertDialogMedia { Lucide(icon = lucide::BLUETOOTH) }
                        AlertDialogTitle {"Allow accessory to connect?"}
                        AlertDialogDescription {
                            "Do you want to allow the USB accessory to connect to this device?"
                        }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel {"Don't allow"}
                        AlertDialogAction {"Allow"}
                    }
                }
            }
        }
    }
}
