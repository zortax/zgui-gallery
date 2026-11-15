use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DialogDemo() -> impl IntoView {
    let name = RwSignal::new_local("Pedro Duarte".to_owned());
    let username = RwSignal::new_local("@peduarte".to_owned());
    let toasts = use_toaster();

    view! {
        Dialog {
            DialogTrigger(variant = ButtonVariant::Outline, class = "dialog-demo-trigger") {
                Lucide(icon = lucide::USER_PEN)
                "Edit profile"
            }
            DialogContent {
                DialogHeader {
                    DialogTitle {"Edit profile"}
                    DialogDescription {
                        "Make changes to your profile here. Click save when you're done."
                    }
                }
                FieldGroup {
                    Field {
                        FieldLabel {"Name"}
                        Input(value = name, label = "Name")
                    }
                    Field {
                        FieldLabel {"Username"}
                        Input(value = username, label = "Username")
                    }
                }
                DialogFooter {
                    DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                    DialogClose(
                        variant = ButtonVariant::Default,
                        on:click = move |_| {
                            if let Some(toasts) = toasts {
                                let saved = format!("Saved {}", name.get_untracked());
                                toasts.push(Toast::new(saved).kind(ToastKind::Success));
                            }
                        }
                    ) {
                        "Save changes"
                    }
                }
            }
        }
    }
}
