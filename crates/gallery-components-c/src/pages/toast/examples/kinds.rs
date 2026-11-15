use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const KINDS: &[(&str, ToastKind, &str, &str)] = &[
    (
        "Normal",
        ToastKind::Normal,
        "Message sent",
        "Delivered to 3 recipients.",
    ),
    (
        "Success",
        ToastKind::Success,
        "Payment received",
        "Invoice #4471 is now paid.",
    ),
    (
        "Info",
        ToastKind::Info,
        "New version available",
        "Restart to update to 2.4.",
    ),
    (
        "Warning",
        ToastKind::Warning,
        "Storage almost full",
        "You have used 92% of 10 GB.",
    ),
    (
        "Error",
        ToastKind::Error,
        "Upload failed",
        "The file is larger than 25 MB.",
    ),
    (
        "Loading",
        ToastKind::Loading,
        "Syncing files",
        "This can take a minute.",
    ),
];

#[component]
pub fn ToastKinds() -> impl IntoView {
    let toasts = use_toaster();
    let buttons = KINDS
        .iter()
        .map(|(label, kind, title, description)| {
            let (kind, title, description) = (*kind, *title, *description);
            view! {
                Button(
                    variant = ButtonVariant::Outline,
                    class = format!("toast-kind-{}", kind.name()),
                    on:click = move |_| {
                        if let Some(toasts) = toasts {
                            toasts.push(Toast::new(title).description(description).kind(kind));
                        }
                    }
                ) {
                    {*label}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { row(class = "doc-row") {{buttons}} }
}
