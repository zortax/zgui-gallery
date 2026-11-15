use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::time::{IntervalHandle, TimeoutHandle};
use zgui::{component, view};

use super::header_bar::HeaderBarProps;
use super::item_detail::ItemDetailProps;
use super::item_list::ItemListProps;
use super::lock_screen::LockScreenProps;
use super::sidebar::SidebarProps;
use super::status_bar::StatusBarProps;
use super::vault::{Nav, Vault, wall_clock};
use super::watchtower_view::WatchtowerViewProps;

/// A password manager: vaults and categories, a searchable item list, the item's fields, a
/// password generator, one-time codes, Watchtower, and a lock screen.
#[component]
pub fn PasswordVault() -> impl IntoView {
    install_stylesheet("block-password-vault", include_str!("block.css"));
    let vault = Vault::new();

    // The clock ticks on the second, so one-time codes change exactly when their 30 seconds
    // are up. A timeout waits for the next whole second, then an interval takes over. Both
    // handles are kept: dropping one cancels it.
    let interval = StoredValue::new_local(None::<IntervalHandle>);
    let align = StoredValue::new_local(None::<TimeoutHandle>);
    let wait = Duration::from_secs_f64(1.0 - wall_clock().fract());
    align.set_value(Some(set_timeout(wait, move || {
        vault.tick();
        interval.set_value(Some(set_interval(Duration::from_secs(1), move || {
            vault.tick()
        })));
    })));

    // Ctrl+L and the other shortcuts work from anywhere in the block, also before anything in
    // the window has focus: a window shortcut routes unfocused keys to the root. The guard is
    // renewed whenever the root is bound, and dropped with the component.
    let root = NodeRef::new();
    let shortcut = StoredValue::new_local(None::<WindowShortcut>);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));
    // Closing the vault takes a secret that is still on the clipboard with it, as locking does.
    on_cleanup_local(move || vault.clear_pending_clipboard());

    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        vault.touch();
        if vault.locked.get_untracked() {
            return;
        }
        let key = ev.key.as_str().map(str::to_ascii_lowercase);
        match (ev.modifiers.control(), key.as_deref(), &ev.key) {
            (true, Some("l"), _) => vault.lock(),
            (true, Some("e"), _) => vault.begin_edit(),
            (true, Some("s"), _) if vault.editing.get_untracked() => vault.save(),
            (false, _, Key::Named(NamedKey::Escape)) if vault.editing.get_untracked() => {
                vault.cancel_edit();
            }
            _ => return,
        }
        ev.prevent_default();
        ev.stop_propagation();
    };
    let watching = move || vault.nav.get() == Nav::Watchtower;

    view! {
        box(
            class = "vault",
            node_ref = root,
            attr:data-editing = move || vault.editing.get().then(|| "true".to_owned()),
            on:key_down = on_key,
            on:pointer_down = move |_| vault.touch()
        ) {
            // Behind the lock screen the vault is out of reach for every input, including a
            // screen reader.
            column(class = "vault__app", a11y:hidden = move || vault.locked.get()) {
                HeaderBar(vault = vault)
                row(class = "vault__body") {
                    Sidebar(vault = vault)
                    // Browsing and Watchtower share one cell and cross-fade.
                    box(class = "vault__main") {
                        row(
                            class = "vault__browse vault-panel",
                            attr:data-active = move || Some((!watching()).to_string())
                        ) {
                            ItemList(vault = vault)
                            ItemDetail(vault = vault)
                        }
                        WatchtowerView(vault = vault)
                    }
                }
                StatusBar(vault = vault)
            }
            LockScreen(vault = vault)
        }
    }
}
