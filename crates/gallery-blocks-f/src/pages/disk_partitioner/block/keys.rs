use zgui::prelude::*;

use super::partitioner::Partitioner;
use super::reasons::Action;

impl Partitioner {
    /// The table's keys, which also work after a press on the bar: the bar hands the focus to
    /// the table. The arrows walk the bar's pieces, Delete queues a delete, Enter opens
    /// Resize/Move (or New, on free space), Ctrl+Z takes the last operation back and Escape
    /// drops a drag.
    pub fn on_key(self, ev: &mut EventCx<'_, events::KeyDown>) {
        match &ev.key {
            Key::Character(text) if ev.modifiers.primary() => {
                match text.to_ascii_lowercase().as_str() {
                    "z" => self.undo(),
                    _ => return,
                }
            }
            Key::Named(key) => match key {
                NamedKey::ArrowUp | NamedKey::ArrowLeft => self.step(-1),
                NamedKey::ArrowDown | NamedKey::ArrowRight => self.step(1),
                NamedKey::Home => self.step(-isize::MAX),
                NamedKey::End => self.step(isize::MAX),
                NamedKey::Delete => self.queue_delete(),
                NamedKey::Enter if self.why_not(Action::New).is_none() => self.open_new(),
                NamedKey::Enter => self.open_resize(),
                NamedKey::Escape if self.drag.with_untracked(Option::is_some) => self.cancel_drag(),
                _ => return,
            },
            _ => return,
        }
        ev.prevent_default();
        ev.stop_propagation();
    }
}
