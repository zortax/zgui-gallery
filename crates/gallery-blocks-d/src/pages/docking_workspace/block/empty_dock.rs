use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dock::Dock;

/// What the dock says once every panel is closed. It is always there, under the stacks, and
/// fades in when the last one goes.
#[component]
pub fn EmptyDock(dock: Dock) -> impl IntoView {
    let empty = move || {
        dock.layout
            .with(|l| l.root.is_none() && l.floats.is_empty())
            .then(|| "true".to_owned())
    };

    view! {
        column(class = "dockw-empty", attr:data-on = empty) {
            box(class = "dockw-empty__icon") { Lucide(icon = lucide::LAYOUT_DASHBOARD, size = IconSize::Xl) }
            text(class = "dockw-empty__title") {"Every panel is closed"}
            text(class = "dockw-empty__hint") {"Open one from the Window menu, or start again."}
            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, on:click = move |_| dock.reset()) {
                Lucide(icon = lucide::ROTATE_CCW)
                "Reset layout"
            }
        }
    }
}
