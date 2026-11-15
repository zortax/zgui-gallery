use core::time::Duration;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui::toast::ToastId;

#[component]
pub fn ToastLifetime() -> impl IntoView {
    let toasts = use_toaster();
    let pinned = StoredValue::new_local(None::<ToastId>);

    let push = move |toast: Toast| {
        if let Some(toasts) = toasts {
            toasts.push(toast);
        }
    };

    view! {
        row(class = "doc-row") {
            Button(variant = ButtonVariant::Outline, on:click = move |_| {
                push(Toast::new("Copied").duration(Duration::from_secs(1)));
            }) {
                "1 second"
            }
            Button(variant = ButtonVariant::Outline, on:click = move |_| {
                push(Toast::new("Saved").description("Stays for the default 4 seconds."));
            }) {
                "Default"
            }
            Button(
                variant = ButtonVariant::Outline,
                class = "toast-persistent",
                on:click = move |_| {
                    if let Some(toasts) = toasts {
                        let id = toasts.push(
                            Toast::new("You are offline")
                                .description("Changes are saved locally until you reconnect.")
                                .kind(ToastKind::Warning)
                                .persistent(),
                        );
                        pinned.set_value(Some(id));
                    }
                }
            ) {
                "Persistent"
            }
            Button(variant = ButtonVariant::Ghost, on:click = move |_| {
                if let (Some(toasts), Some(id)) = (toasts, pinned.get_value()) {
                    toasts.dismiss(id);
                }
            }) {
                "Back online"
            }
            Button(variant = ButtonVariant::Ghost, on:click = move |_| {
                if let Some(toasts) = toasts {
                    toasts.clear();
                }
            }) {
                "Dismiss all"
            }
        }
    }
}
