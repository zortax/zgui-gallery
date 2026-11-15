use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::vocab::SharedString;
use zgui::{component, view};
use zgui_ui::form::{FormFieldContext, use_form_field};
use zgui_ui::prelude::*;

/// A password field with a button that shows or hides what was typed.
#[component]
pub fn PasswordInput(
    value: RwSignal<String, LocalStorage>,
    #[prop(into, default = "Password".to_owned())] placeholder: String,
) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    let invalid =
        Signal::derive_local(move || field.is_some_and(|field| field.shown_error().is_some()));
    let revealed = RwSignal::new_local(false);
    let icon = Signal::derive_local(move || {
        if revealed.get() {
            lucide::EYE_OFF
        } else {
            lucide::EYE
        }
    });
    let toggle_label = move || {
        SharedString::from(if revealed.get() {
            "Hide password"
        } else {
            "Show password"
        })
    };

    view! {
        InputGroup(invalid = invalid) {
            InputGroupInput(
                value = value,
                secure = Signal::derive_local(move || !revealed.get()),
                placeholder = placeholder,
                invalid = invalid,
                node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
                {..attrs}
            )
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    a11y:label = toggle_label,
                    a11y:toggled_on = revealed,
                    on:click = move |_| revealed.update(|on| *on = !*on)
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
        }
    }
}
