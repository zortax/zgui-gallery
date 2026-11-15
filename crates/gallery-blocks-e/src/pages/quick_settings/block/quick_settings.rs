use core::time::Duration;

use zgui::prelude::*;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};

use super::blackout::BlackoutProps;
use super::end_session_dialog::EndSessionDialogProps;
use super::flyout::FlyoutProps;
use super::lock_screen::LockScreenProps;
use super::screen_filters::ScreenFiltersProps;
use super::shell::Shell;
use super::top_bar::TopBarProps;
use super::wallpaper::WallpaperProps;

/// A desktop with its quick settings open: the wallpaper, the top panel with the clock and the
/// tray, and the flyout under the tray button with its tiles, sliders, player and notifications.
#[component]
pub fn QuickSettings() -> impl IntoView {
    install_stylesheet("block-quick-settings", include_str!("block.css"));
    let shell = Shell::new();

    // The clock, the player and the battery move once a second. That is periodic behaviour,
    // not animation, so a timer is right for it; the handle is kept for the component's
    // lifetime, because dropping it stops the clock.
    let clock = StoredValue::new_local(None::<IntervalHandle>);
    clock.set_value(Some(set_interval(Duration::from_secs(1), move || {
        shell.tick()
    })));

    // Escape steps out of a sub-page, then out of the flyout, wherever the focus is in it.
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if matches!(ev.key, Key::Named(NamedKey::Escape)) && shell.open.get_untracked() {
            shell.escape();
            ev.prevent_default();
            ev.stop_propagation();
        }
    };

    view! {
        box(class = "qs", on:key_down = on_key) {
            // Everything under the lock screen and the dialog is out of reach meanwhile, for
            // the pointer, the keyboard and a screen reader alike.
            box(
                class = "qs__desktop",
                a11y:hidden = move || shell.locked.get() || shell.asking_to_end().is_some()
            ) {
                Wallpaper(shell = shell)
                TopBar(shell = shell)
                Flyout(shell = shell)
            }
            EndSessionDialog(shell = shell)
            LockScreen(shell = shell)
            Blackout(shell = shell)
            ScreenFilters(shell = shell)
        }
    }
}
