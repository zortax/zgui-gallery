use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const LINK: &str = "https://zgui.dev/docs/invite/8f2a-4c1e";

#[component]
pub fn DialogCustomClose() -> impl IntoView {
    install_stylesheet(
        "example-dialog-custom-close",
        include_str!("custom_close.css"),
    );
    let toasts = use_toaster();
    // Taken once while the component is built; the listener uses this copy.
    let clipboard = StoredValue::new_local(try_use_clipboard());

    view! {
        Dialog {
            DialogTrigger(variant = ButtonVariant::Outline, class = "dialog-share-trigger") {
                Lucide(icon = lucide::SHARE_2)
                "Share"
            }
            DialogContent(dismiss_control = false) {
                DialogHeader {
                    DialogTitle {"Share link"}
                    DialogDescription {"Anyone who has this link will be able to view this."}
                }
                row(class = "dialog-share") {
                    Input(
                        default_value = LINK,
                        read_only = true,
                        label = "Link",
                        class = "dialog-share__link"
                    )
                    Button(
                        size = ButtonSize::Icon,
                        a11y:label = "Copy link",
                        on:click = move |_| {
                            if let Some(clipboard) = clipboard.get_value() {
                                clipboard.set_text(ClipboardKind::Standard, LINK);
                            }
                            if let Some(toasts) = toasts {
                                toasts.push(Toast::new("Link copied").kind(ToastKind::Success));
                            }
                        }
                    ) {
                        Lucide(icon = lucide::COPY)
                    }
                }
                DialogFooter(class = "dialog-share__footer") {
                    DialogClose(variant = ButtonVariant::Secondary) {"Close"}
                }
            }
        }
    }
}
