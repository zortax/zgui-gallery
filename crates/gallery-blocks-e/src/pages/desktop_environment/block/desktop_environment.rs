use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};

use super::desk::DeskProps;
use super::desktop::Desktop;
use super::keys;
use super::lock_screen::LockScreenProps;
use super::prefs::Buttons;
use super::top_panel::TopPanelProps;
use super::wallpaper::WallpaperProps;

/// A desktop inside a frame: the wallpaper, the top panel, the desktop area with its icons and
/// windows, the dock, the overview and the window switcher.
#[component]
pub fn DesktopEnvironment() -> impl IntoView {
    install_stylesheet("block-desktop-environment", include_str!("block.css"));
    let desktop = Desktop::new();
    let root = NodeRef::new();

    // The clock moves once a second. That is periodic behaviour, not animation, so a timer is
    // right for it; dropping the handle would stop the clock.
    let clock = StoredValue::new_local(None::<IntervalHandle>);
    clock.set_value(Some(set_interval(Duration::from_secs(1), move || {
        desktop.tick()
    })));

    // The desktop's keys reach it from anywhere inside it, and from the window while nothing
    // has the focus.
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    // The accent colour from Settings is the desktop's primary colour, so the controls inside
    // its windows follow it as well as its own selections.
    let accent = move || desktop.prefs.accent_color().map(str::to_owned);
    let on_accent = move || desktop.prefs.accent_color().map(|_| "#ffffff".to_owned());
    let buttons = move || match desktop.prefs.buttons.get() {
        Buttons::Right => Some("right".to_owned()),
        Buttons::Left => Some("left".to_owned()),
    };

    view! {
        box(
            node_ref = root,
            class = "de",
            attr:data-buttons = buttons,
            attr:data-overview = move || Some(desktop.overview.get().to_string()),
            on:key_down:capture = move |ev| keys::key_down(desktop, ev),
            on:key_up:capture = move |ev| keys::key_up(desktop, ev)
        ) {
            // Under the lock screen the session is out of reach, for the pointer, the keyboard
            // and a screen reader alike.
            box(
                class = "de__session",
                var:--zui-color-primary = accent,
                var:--zui-color-ring = accent,
                var:--zui-color-primary-foreground = on_accent,
                a11y:hidden = move || desktop.locked.get()
            ) {
                Wallpaper(desktop = desktop)
                TopPanel(desktop = desktop)
                Desk(desktop = desktop)
            }
            LockScreen(desktop = desktop)
        }
    }
}
