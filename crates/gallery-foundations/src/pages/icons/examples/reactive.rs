use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::chevron::{CHEVRON_DOWN, CHEVRON_RIGHT};
use zgui_ui_icons::set::ui::SPINNER;

/// A square with a square hole: one outline, the hole wound the other way.
const FRAME: IconData = IconData::new(
    "frame",
    24.0,
    "M3 3 L21 3 L21 21 L3 21 Z M7 7 L7 17 L17 17 L17 7 Z",
);

#[component]
pub fn ReactiveIcons() -> impl IntoView {
    install_stylesheet("example-icons-reactive", include_str!("reactive.css"));
    let open = RwSignal::new_local(false);
    // `icon` is a signal: one element whose outline changes, not two branches.
    let chevron = Signal::derive_local(move || {
        if open.get() {
            CHEVRON_DOWN
        } else {
            CHEVRON_RIGHT
        }
    });

    view! {
        row(class = "reactive-icons") {
            column(class = "disclosure") {
                control(
                    class = "disclosure__trigger",
                    a11y:role = Role::Button,
                    a11y:expanded = move || open.get(),
                    on:click = move |_| open.update(|o| *o = !*o)
                ) {
                    Icon(icon = chevron)
                    text {"Advanced settings"}
                }
                if move || open.get() {
                    text(class = "disclosure__body") {"Nothing to see here, yet."}
                } else {}
            }
            row(class = "reactive-icons__custom") {
                Icon(icon = FRAME, size = IconSize::Xl, label = "Crop")
                Icon(icon = SPINNER, size = IconSize::Xl, class = "spin", label = "Loading")
            }
        }
    }
}
