use zgui::prelude::*;
use zgui::vocab::SharedString;
use zgui::{component, view};

/// A switch built from plain elements: a role, a name, state for CSS and state for assistive
/// technology, and one listener for pointer, keyboard and screen reader alike.
#[component]
fn PlainSwitch(on: RwSignal<bool>, #[prop(into)] caption: String) -> impl IntoView {
    let name = NodeRef::new();

    view! {
        row(class = "plain-switch") {
            label(class = "plain-switch__caption", node_ref = name) {{caption}}
            control(
                class = "plain-switch__track",
                // For CSS: matched by `:checked`.
                state:checked = move || on.get(),
                // For assistive technology: what it is, what names it, what state it is in.
                a11y:role = Role::Switch,
                a11y:labelled_by = name,
                a11y:toggled_on = move || on.get(),
                a11y:state_description = move || {
                    SharedString::from(if on.get() { "on" } else { "off" })
                },
                // Enter and Space on a focused element dispatch a real click.
                on:click = move |_| on.update(|value| *value = !*value)
            ) {
                box(class = "plain-switch__thumb")
            }
        }
    }
}

#[component]
pub fn AccessibleSwitch() -> impl IntoView {
    install_stylesheet("example-a11y-switch", include_str!("switch.css"));
    let wifi = RwSignal::new(true);
    let bluetooth = RwSignal::new(false);

    view! {
        column(class = "plain-switches") {
            PlainSwitch(on = wifi, caption = "Wi-Fi")
            PlainSwitch(on = bluetooth, caption = "Bluetooth")
            text(class = "plain-switches__note") {
                {move || format!(
                    "A screen reader hears: \u{201c}Wi-Fi, switch, {}\u{201d}",
                    if wifi.get() { "on" } else { "off" }
                )}
            }
        }
    }
}
