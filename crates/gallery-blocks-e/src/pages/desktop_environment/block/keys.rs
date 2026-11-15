use zgui::prelude::*;

use super::desktop::Desktop;
use super::window::Layout;

/// The desktop's own keys. They are read on the way down, in the capture phase, before the
/// focused window sees them: a terminal or a text field never gets to keep Alt+Tab, as with a
/// real compositor.
pub fn key_down(desktop: Desktop, ev: &mut EventCx<'_, events::KeyDown>) {
    if desktop.locked.get_untracked() {
        return;
    }
    let m = ev.modifiers;
    let switching = desktop.switcher.open.get_untracked();
    let handled = match &ev.key {
        Key::Named(NamedKey::Super | NamedKey::Meta) if !ev.repeat => {
            desktop.toggle_overview();
            true
        }
        Key::Named(NamedKey::Tab) if m.alt() => {
            desktop.switch_step(m.shift());
            true
        }
        Key::Named(NamedKey::ArrowRight) if switching => {
            desktop.switch_step(false);
            true
        }
        Key::Named(NamedKey::ArrowLeft) if switching => {
            desktop.switch_step(true);
            true
        }
        Key::Named(NamedKey::Enter) if switching => {
            desktop.switch_finish();
            true
        }
        Key::Named(NamedKey::Escape) => desktop.escape(),
        Key::Named(NamedKey::F4) if m.alt() => {
            if let Some(app) = desktop.focused_untracked() {
                desktop.close(app);
            }
            true
        }
        Key::Named(arrow) if m.control() && m.alt() => {
            let layout = match arrow {
                NamedKey::ArrowLeft => Layout::Left,
                NamedKey::ArrowRight => Layout::Right,
                NamedKey::ArrowUp => Layout::Maximized,
                NamedKey::ArrowDown => Layout::Free,
                _ => return,
            };
            desktop.tile_focused(layout);
            true
        }
        _ => false,
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}

/// Letting go of Alt brings the window the switcher is on forward.
pub fn key_up(desktop: Desktop, ev: &mut EventCx<'_, events::KeyUp>) {
    if matches!(ev.key, Key::Named(NamedKey::Alt)) && desktop.switcher.open.get_untracked() {
        desktop.switch_finish();
        ev.prevent_default();
        ev.stop_propagation();
    }
}
