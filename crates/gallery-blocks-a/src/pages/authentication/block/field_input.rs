use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::form::{FormFieldContext, use_form_field};
use zgui_ui::prelude::*;

/// An `Input` that joins the `FormField` it is written in.
///
/// It binds the field's control handle, so a failed submit can focus it, and spreads the
/// field's attributes, which mark it invalid and point it at the right message.
#[component]
pub fn FieldInput(
    value: RwSignal<String, LocalStorage>,
    #[prop(into)] placeholder: String,
) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();

    view! {
        Input(
            value = value,
            placeholder = placeholder,
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}
