use zgui::prelude::*;

use super::presets::Preset;
use super::workspace::Workspace;

/// The workspace's keys. Returns whether the key was one of them.
///
/// Escape first cancels a drag in progress, and otherwise restores a maximised stack.
pub fn dock_key(ws: Workspace, key: &Key, modifiers: Modifiers) -> bool {
    let dock = ws.dock;
    let (ctrl, shift, alt) = (modifiers.control(), modifiers.shift(), modifiers.alt());
    let focused = dock.focused.get_untracked();
    match key {
        Key::Named(NamedKey::Escape) if !ctrl && !alt => {
            return dock.cancel_drag() || dock.restore();
        }
        Key::Named(NamedKey::F12) if ctrl && shift => {
            if let Some(id) = focused.and_then(|p| dock.stack_of(p)) {
                dock.toggle_maximize(id);
            }
        }
        Key::Named(NamedKey::PageUp) if ctrl && shift => {
            if let Some(panel) = focused {
                dock.nudge(panel, -1);
            }
        }
        Key::Named(NamedKey::PageDown) if ctrl && shift => {
            if let Some(panel) = focused {
                dock.nudge(panel, 1);
            }
        }
        Key::Character(c) if alt && !ctrl => {
            let Some(preset) = c
                .parse::<usize>()
                .ok()
                .and_then(|n| Preset::ALL.get(n.wrapping_sub(1)))
            else {
                return false;
            };
            dock.apply(*preset);
        }
        Key::Character(c) if ctrl && !shift && c.eq_ignore_ascii_case("s") => ws.studio.save(),
        _ => return false,
    }
    true
}
