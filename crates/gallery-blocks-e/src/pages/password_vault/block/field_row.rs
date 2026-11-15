use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::copy_button::CopyButtonProps;
use super::data::FieldKind;
use super::reveal_button::RevealButtonProps;
use super::secret_value::SecretValueProps;
use super::vault::{Copied, Vault};

/// One field: its label, its value, and the buttons that act on it.
///
/// The value sits in a box of one fixed height. In edit mode an `Input` is mounted in the same
/// grid cell over the text, with the same padding, so the characters stay where they were and
/// nothing around the field moves. A secret is masked until revealed.
#[component]
pub fn FieldRow(vault: Vault, index: usize, field: usize) -> impl IntoView {
    let spec = vault.with_item(index, |item| item.spec().fields[field]);
    let secret = spec.kind == FieldKind::Concealed;
    let value = Signal::derive_local(move || vault.shown_value(index, field));
    let draft = Binding::controlled(value, move |text: String| vault.edit_value(field, text));
    let mono = matches!(spec.kind, FieldKind::Mono | FieldKind::Concealed);
    let masked = Signal::derive_local(move || secret && !vault.is_revealed(field));
    let shown = if secret {
        AnyView::new(view! { SecretValue(vault = vault, field = field, value = value) })
    } else {
        AnyView::new(view! {
            text(class = "vault-field__text", attr:data-mono = mono.then(|| "true".to_owned())) {{
                move || value.get()
            }}
        })
    };
    let reveal = secret.then(|| view! { RevealButton(vault = vault, field = field) }.into_view());

    view! {
        row(class = "vault-field", attr:data-kind = format!("{:?}", spec.kind).to_lowercase()) {
            column(class = "vault-field__main") {
                text(class = "vault-field__label") {{spec.label}}
                box(class = "vault-field__slot") {
                    {shown}
                    if move || vault.editing.get() {
                        Input(
                            value = draft,
                            secure = masked,
                            label = spec.label,
                            class = if mono { "vault-input vault-input--mono" } else { "vault-input" }
                        )
                    } else {}
                }
            }
            row(class = "vault-field__actions") {
                {reveal}
                CopyButton(vault = vault, what = Copied::Field(index, field), text = value, label = spec.label)
            }
        }
    }
}
