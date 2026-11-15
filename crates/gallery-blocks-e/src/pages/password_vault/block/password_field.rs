use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::copy_button::CopyButtonProps;
use super::generator_popover::GeneratorPopoverProps;
use super::reveal_button::RevealButtonProps;
use super::secret_value::SecretValueProps;
use super::strength::estimate;
use super::strength_meter::StrengthMeterProps;
use super::vault::{Copied, Vault};

/// The item's password: masked or in clear, how strong it is, and the generator.
///
/// The meter reads the draft while editing, so it answers as the user types.
#[component]
pub fn PasswordField(vault: Vault, index: usize, field: usize) -> impl IntoView {
    let label = vault.with_item(index, |item| item.spec().fields[field].label);
    let value = Signal::derive_local(move || vault.shown_value(index, field));
    let draft = Binding::controlled(value, move |text: String| vault.edit_value(field, text));
    let masked = Signal::derive_local(move || !vault.is_revealed(field));
    let bits = Signal::derive_local(move || value.with(|v| estimate(v)));

    view! {
        row(class = "vault-field vault-field--password") {
            column(class = "vault-field__main") {
                text(class = "vault-field__label") {{label}}
                box(class = "vault-field__slot") {
                    SecretValue(vault = vault, field = field, value = value)
                    if move || vault.editing.get() {
                        Input(
                            value = draft,
                            secure = masked,
                            label = label,
                            class = "vault-input vault-input--mono"
                        )
                    } else {}
                }
                StrengthMeter(bits = bits)
            }
            row(class = "vault-field__actions") {
                RevealButton(vault = vault, field = field)
                CopyButton(vault = vault, what = Copied::Field(index, field), text = value, label = label)
                GeneratorPopover(vault = vault, compact = true)
            }
        }
    }
}
