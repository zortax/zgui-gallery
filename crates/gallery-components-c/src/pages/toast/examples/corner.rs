use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CORNERS: &[(&str, ToastCorner)] = &[
    ("Top left", ToastCorner::TopLeft),
    ("Top right", ToastCorner::TopRight),
    ("Bottom left", ToastCorner::BottomLeft),
    ("Bottom right", ToastCorner::BottomRight),
];

#[component]
pub fn ToastCorners() -> impl IntoView {
    // Each Toaster publishes its own queue to what is inside it. An application has one,
    // around its root; four are used here only to show the corners.
    let corners = CORNERS
        .iter()
        .map(|(label, corner)| {
            view! {
                Toaster(corner = *corner, limit = 2_usize) {
                    Announce(label = label)
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { row(class = "doc-row") {{corners}} }
}

#[component]
fn Announce(label: &'static str) -> impl IntoView {
    let toasts = use_toaster();
    view! {
        Button(
            variant = ButtonVariant::Outline,
            class = format!("toast-corner-{}", label.to_lowercase().replace(' ', "-")),
            on:click = move |_| {
                if let Some(toasts) = toasts {
                    toasts.push(Toast::new(format!("Hello from the {}", label.to_lowercase())));
                }
            }
        ) {
            {label}
        }
    }
}
