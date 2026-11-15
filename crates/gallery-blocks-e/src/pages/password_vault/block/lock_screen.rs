use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::FocusScopeProps;

use super::data::{ACCOUNT, MASTER_PASSWORD};
use super::vault::Vault;

/// The lock screen: a blurred veil over the whole vault, and the master password.
///
/// It is always mounted and only fades (to `visibility: hidden` while unlocked), and the error
/// under the field has a line of its own that is there before any error is, so a wrong
/// password moves nothing.
#[component]
pub fn LockScreen(vault: Vault) -> impl IntoView {
    // While locked, Tab stays inside the card. A modal trap also moves focus into it, to the
    // master password, and gives it back to where it was on unlocking.
    let locked = Signal::derive_local(move || vault.locked.get());
    let master = Binding::controlled(
        Signal::derive_local(move || vault.master.get()),
        move |text: String| vault.type_master(text),
    );
    let wrong = Signal::derive_local(move || vault.unlock_error.with(Option::is_some));
    let error = move || vault.unlock_error.get().unwrap_or_default();
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if matches!(ev.key, Key::Named(NamedKey::Enter)) {
            vault.unlock();
            ev.prevent_default();
        }
    };

    view! {
        box(
            class = "vault-lock",
            attr:data-locked = move || vault.locked.get().then(|| "true".to_owned())
        ) {
            FocusScope(trapped = locked, options = FocusTrapOptions::MODAL) {
                column(
                    class = "vault-lock__card",
                    a11y:role = {Role::Dialog},
                    a11y:label = "Keyvale is locked",
                    on:key_down = on_key
                ) {
                    box(class = "vault-lock__badge") { Lucide(icon = lucide::LOCK_KEYHOLE) }
                    text(class = "vault-lock__title") {"Keyvale is locked"}
                    text(class = "vault-lock__account") {{ACCOUNT}}
                    Input(
                        value = master,
                        secure = Signal::stored_local(true),
                        invalid = wrong,
                        placeholder = "Master password",
                        label = "Master password",
                        class = "vault-lock__field"
                    )
                    text(
                        class = "vault-lock__error",
                        attr:data-shown = move || wrong.get().then(|| "true".to_owned()),
                        a11y:live = zgui::vocab::Live::Assertive
                    ) {{move || error()}}
                    Button(class = "vault-lock__unlock", on:click = move |_| vault.unlock()) {
                        Lucide(icon = lucide::LOCK_KEYHOLE_OPEN)
                        "Unlock"
                    }
                    row(class = "vault-lock__hint") {
                        text {"Demo master password:"}
                        Kbd {{MASTER_PASSWORD}}
                    }
                }
            }
        }
    }
}
