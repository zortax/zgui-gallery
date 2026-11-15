use core::time::Duration;

use zgui::prelude::*;

use super::clips::Clip;
use super::data::ClipKind;
use super::state::{Hud, Mode, Runner, Toast};

/// How long a toast holds the footer.
const TOAST: Duration = Duration::from_millis(2_400);

/// The clipboard history, and the two ways the launcher tells you what it did.
impl Runner {
    /// Puts `text` on the desktop's clipboard and at the top of the history. Something that was
    /// in the history already moves up rather than appearing twice.
    pub fn copy(self, kind: ClipKind, text: &str, caption: &str) {
        self.clipboard.with_value(|clipboard| {
            if let Some(clipboard) = clipboard {
                clipboard.set_text(ClipboardKind::Standard, text.to_owned());
            }
        });
        let id = self.next_id();
        self.clips.update(|clips| {
            let pinned = clips
                .iter()
                .position(|c| c.content == text)
                .map(|at| clips.remove(at).pinned);
            clips.insert(
                0,
                Clip {
                    id,
                    kind,
                    content: text.to_owned(),
                    caption: caption.to_owned(),
                    source: "Launcher".to_owned(),
                    age: 0,
                    pinned: pinned.unwrap_or(false),
                },
            );
        });
    }

    /// Pins a clip above the rest of the history, or lets it go back among them.
    pub fn toggle_pin(self, id: u32) {
        let mut pinned = false;
        self.clips.update(|clips| {
            if let Some(clip) = clips.iter_mut().find(|c| c.id == id) {
                clip.pinned = !clip.pinned;
                pinned = clip.pinned;
            }
        });
        self.say(if pinned {
            "Pinned to the top"
        } else {
            "Unpinned"
        });
        self.reveal_pick();
    }

    /// Deletes a clip; the selection moves to the one that takes its place.
    pub fn delete_clip(self, id: u32) {
        let next = self.clip_layout.with_untracked(|l| {
            let at = l.order.iter().position(|i| *i == id)?;
            l.order
                .get(at + 1)
                .or_else(|| at.checked_sub(1).and_then(|b| l.order.get(b)))
                .copied()
        });
        self.clips.update(|clips| clips.retain(|c| c.id != id));
        self.clip_pick.set(next);
        self.say("Entry deleted");
    }

    /// Deletes everything that is not pinned.
    pub fn clear_unpinned(self) {
        let gone = self
            .clips
            .with_untracked(|c| c.iter().filter(|c| !c.pinned).count());
        self.clips.update(|clips| clips.retain(|c| c.pinned));
        self.select_first();
        self.say(&format!("Deleted {gone} entries"));
    }

    /// A short line in the footer, in the slot the mode's name has, for a moment. A timer is
    /// right for this: it is a delay, not an animation, and dropping the handle cancels it.
    pub fn say(self, text: &str) {
        let id = self.next_id();
        self.toast.set(Some(Toast {
            id,
            text: text.to_owned(),
        }));
        let toast = self.toast;
        self.toast_timer.set_value(Some(set_timeout(TOAST, move || {
            if toast.with_untracked(|t| t.as_ref().is_some_and(|t| t.id == id)) {
                toast.set(None);
            }
        })));
    }

    /// Closes the window and lets the desktop say what happened, the way a launcher does once
    /// it is out of the way. It comes back to an empty root search.
    pub fn finish(
        self,
        text: String,
        icon: &'static str,
        tint: Option<&'static str>,
        glyph: Option<String>,
    ) {
        self.hud.set(Some(Hud {
            id: self.next_id(),
            text,
            icon,
            tint,
            glyph,
        }));
        self.hide();
        self.enter(Mode::Root);
    }
}
