use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn StyleBindings() -> impl IntoView {
    install_stylesheet("example-styling-bindings", include_str!("bindings.css"));
    let hue = RwSignal::new_local(250.0);
    let radius = RwSignal::new_local(16.0);
    let lifted = RwSignal::new_local(false);
    let depth = move || Some(if lifted.get() { "lifted" } else { "flat" }.to_owned());

    view! {
        row(class = "bindings") {
            column(class = "bindings__controls") {
                text(class = "bindings__label") {"var:--hue"}
                Slider(value = hue, max = 360.0, label = "Hue")
                text(class = "bindings__label") {"style:border-radius"}
                Slider(value = radius, max = 48.0, label = "Corner radius")
                row(class = "bindings__switch") {
                    Switch(checked = lifted, a11y:label = "Lifted")
                    text(class = "bindings__label") {"attr:data-depth"}
                }
            }
            box(
                class = "bindings__swatch",
                // A custom property: the sheet decides which properties read it.
                var:--hue = move || Some(format!("{:.0}", hue.get())),
                // One inline declaration. Closures return Option<String>; None removes it.
                style:border-radius = move || Some(format!("{:.0}px", radius.get())),
                // An attribute selectors can match.
                attr:data-depth = depth
            ) {
                text(class = "bindings__value") {
                    {move || format!("oklch(0.7 0.16 {:.0})", hue.get())}
                }
            }
        }
    }
}
