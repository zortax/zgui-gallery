use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn PopoverForm() -> impl IntoView {
    install_stylesheet("example-popover-form", include_str!("form.css"));
    let feedback = RwSignal::new_local(String::new());
    let toasts = use_toaster();

    view! {
        Popover {
            PopoverTrigger(variant = ButtonVariant::Outline, class = "popover-form-trigger") {
                Lucide(icon = lucide::MESSAGE_SQUARE)
                "Feedback"
            }
            PopoverContent(class = "popover-feedback") {
                Textarea(
                    value = feedback,
                    label = "Feedback",
                    placeholder = "Ideas to improve this page…"
                )
                row(class = "popover-feedback__actions") {
                    text(class = "popover-feedback__count") {
                        {move || format!("{}/280", feedback.with(String::len))}
                    }
                    spacer()
                    PopoverClose(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {"Cancel"}
                    PopoverClose(
                        variant = ButtonVariant::Default,
                        size = ButtonSize::Sm,
                        on:click = move |_| {
                            feedback.set(String::new());
                            if let Some(toasts) = toasts {
                                toasts.push(
                                    Toast::new("Thanks for the feedback").kind(ToastKind::Success),
                                );
                            }
                        }
                    ) {
                        "Send"
                    }
                }
            }
        }
    }
}
