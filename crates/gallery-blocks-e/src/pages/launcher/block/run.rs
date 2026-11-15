use gallery_kit::icons::lucide;
use zgui::prelude::*;

use super::actions::Action;
use super::data::{ClipKind, Detail, Does, ENTRIES};
use super::emoji::glyph;
use super::emoji_data::EMOJIS;
use super::state::{Current, Mode, Runner, Surface};

/// What each action does.
impl Runner {
    /// Does `action` to the current item.
    pub fn run(self, action: Action) {
        self.surface.set(None);
        let current = self.current.get_untracked();
        match (action, current) {
            (_, Current::Nothing) => {}
            (Action::Primary, current) => self.primary(current),
            (Action::CopyExpression, Current::Answer(answer)) => {
                self.copy(ClipKind::Text, &answer.input, "");
                self.finish(
                    format!("Copied “{}”", answer.input),
                    lucide::COPY,
                    None,
                    None,
                );
            }
            (Action::NewWindow, Current::Entry(entry)) => {
                self.launch(entry, "Opening a new window of")
            }
            (Action::ShowInFiles, Current::Entry(entry)) => {
                self.finish(
                    format!("Showing {} in Files", ENTRIES[entry].title),
                    lucide::FOLDER_OPEN,
                    Some("#3b82f6"),
                    None,
                );
            }
            (Action::CopyName, Current::Entry(entry)) => self.copy_and_close(ENTRIES[entry].title),
            (Action::CopyPath, Current::Entry(entry)) => {
                if let Detail::File { folder, .. } = ENTRIES[entry].detail {
                    self.copy_and_close(&format!("{folder}/{}", ENTRIES[entry].title));
                }
            }
            (Action::CopyLink, Current::Entry(entry)) => {
                if let Detail::Link { url, .. } = ENTRIES[entry].detail {
                    self.copy(
                        ClipKind::Link,
                        &format!("https://{url}"),
                        ENTRIES[entry].title,
                    );
                    self.finish("Copied the URL".to_owned(), lucide::LINK, None, None);
                }
            }
            (Action::Favourite, Current::Entry(entry)) => {
                let now = !self.is_favourite(entry);
                self.favourites.update(|f| {
                    if now {
                        f.push(entry)
                    } else {
                        f.retain(|e| *e != entry)
                    }
                });
                self.say(if now {
                    "Added to Favourites"
                } else {
                    "Removed from Favourites"
                });
            }
            (Action::Quit, Current::Entry(entry)) => {
                let title = ENTRIES[entry].title;
                let running = self.launched.with_untracked(|l| l.contains(&entry));
                self.launched.update(|l| l.retain(|e| *e != entry));
                self.say(&if running {
                    format!("Quit {title}")
                } else {
                    format!("{title} is not running")
                });
            }
            (Action::CopyEmoji, Current::Emoji(index)) => {
                let text = glyph(index, self.tone.get_untracked());
                self.copy(ClipKind::Text, &text, "");
                self.finish(
                    "Copied to the clipboard".to_owned(),
                    lucide::COPY,
                    None,
                    Some(text),
                );
            }
            (Action::CopyCode, Current::Emoji(index)) => {
                self.copy_and_close(&format!(":{}:", EMOJIS[index].code))
            }
            (Action::SkinTone, Current::Emoji(_)) => self.surface.set(Some(Surface::SkinTone)),
            (Action::CopyClip, Current::Clip(clip)) => {
                self.copy(clip.kind, &clip.content, &clip.caption);
                self.say("Copied to the clipboard");
            }
            (Action::Pin, Current::Clip(clip)) => self.toggle_pin(clip.id),
            (Action::Delete, Current::Clip(clip)) => self.delete_clip(clip.id),
            (Action::ClearUnpinned, Current::Clip(_)) => self.clear_unpinned(),
            _ => {}
        }
    }

    fn primary(self, current: Current) {
        match current {
            Current::Nothing => {}
            Current::Answer(answer) => {
                self.copy(ClipKind::Text, &answer.value, "");
                self.finish(
                    format!("Copied {} to the clipboard", answer.value),
                    lucide::COPY,
                    None,
                    None,
                );
            }
            Current::Entry(entry) => self.open_entry(entry),
            Current::Emoji(index) => {
                let text = glyph(index, self.tone.get_untracked());
                self.copy(ClipKind::Text, &text, "");
                self.finish(
                    "Pasted into Firefox".to_owned(),
                    lucide::CLIPBOARD_PASTE,
                    None,
                    Some(text),
                );
            }
            Current::Clip(clip) => {
                self.copy(clip.kind, &clip.content, &clip.caption);
                self.finish(
                    "Pasted into Firefox".to_owned(),
                    lucide::CLIPBOARD_PASTE,
                    None,
                    None,
                );
            }
        }
    }

    fn open_entry(self, index: usize) {
        let entry = &ENTRIES[index];
        match entry.detail {
            Detail::App { .. } => self.launch(index, "Opening"),
            Detail::File { .. } => self.launch(index, "Opening"),
            Detail::Link { url, .. } => {
                let host = url.split('/').next().unwrap_or(url);
                self.finish(
                    format!("Opening {host} in Firefox"),
                    entry.icon,
                    Some(entry.tint),
                    None,
                );
            }
            Detail::Command { does, .. } => match does {
                Does::Emoji => self.enter(Mode::Emoji),
                Does::Clipboard => self.enter(Mode::Clipboard),
                Does::DoNotDisturb => {
                    self.dnd.update(|on| *on = !*on);
                    self.say(if self.dnd.get_untracked() {
                        "Do Not Disturb is on"
                    } else {
                        "Do Not Disturb is off"
                    });
                }
                Does::PickColor => {
                    self.copy(ClipKind::Color, "#3D8BFD", "");
                    self.finish("Copied #3D8BFD".to_owned(), lucide::PIPETTE, None, None);
                }
                Does::Hud(text) => self.finish(text.to_owned(), entry.icon, None, None),
            },
        }
    }

    /// Opens an app or a file: the window closes and its icon zooms up out of where it was.
    fn launch(self, index: usize, verb: &str) {
        let entry = &ENTRIES[index];
        self.launched.update(|l| {
            l.retain(|e| *e != index);
            l.push(index);
        });
        self.finish(
            format!("{verb} {}", entry.title),
            entry.icon,
            Some(entry.tint),
            None,
        );
    }

    fn copy_and_close(self, text: &str) {
        self.copy(ClipKind::Text, text, "");
        self.finish(format!("Copied “{text}”"), lucide::COPY, None, None);
    }
}
