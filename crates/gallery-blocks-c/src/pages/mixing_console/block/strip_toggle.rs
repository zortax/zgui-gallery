use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};

/// One of a strip's square buttons: mute, solo, record-arm, mono or dim. It lights in its
/// kind's colour when on; turning it on or off changes only colours, never its size. A button
/// that does not apply to the channel stays in place, disabled.
#[component]
pub fn StripToggle(
    /// The letter on the button.
    glyph: &'static str,
    /// What it is called, for a reader and the tooltip.
    #[prop(into)]
    label: String,
    /// Which colour it lights in: `mute`, `solo`, `arm` or `master`.
    kind: &'static str,
    on: Signal<bool, LocalStorage>,
    #[prop(default = false)] disabled: bool,
    /// Whether it blinks while on, as an armed track does while recording.
    #[prop(into, default = Signal::stored_local(false))]
    blink: Signal<bool, LocalStorage>,
    #[prop(into, optional)] class: Classes,
    #[prop(attrs)] attrs: Attrs,
) -> impl IntoView {
    view! {
        control(
            class = "mx-toggle",
            tabindex = Focus::Sequential,
            state:disabled = disabled,
            a11y:disabled = disabled,
            attr:data-kind = kind,
            attr:data-on = move || on.get().then(|| "true".to_owned()),
            attr:data-blink = move || (on.get() && blink.get()).then(|| "true".to_owned()),
            a11y:role = {Role::Button},
            a11y:label = label,
            a11y:toggled_on = move || on.get(),
            {..attrs},
            class = class
        ) {
            {glyph}
        }
    }
}
