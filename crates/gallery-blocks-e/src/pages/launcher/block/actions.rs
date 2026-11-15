use gallery_kit::icons::lucide;
use zgui::prelude::*;

use super::data::{Detail, ENTRIES};
use super::emoji_data::EMOJIS;
use super::state::{Current, Runner};

/// Something that can be done to the selected item.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// What Enter does.
    Primary,
    NewWindow,
    ShowInFiles,
    CopyName,
    CopyPath,
    CopyLink,
    Favourite,
    Quit,
    CopyExpression,
    CopyEmoji,
    CopyCode,
    SkinTone,
    CopyClip,
    Pin,
    Delete,
    ClearUnpinned,
}

/// One line of the actions panel: what it says, its icon and its shortcut.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionItem {
    pub action: Action,
    pub label: String,
    pub icon: &'static str,
    pub keys: &'static [&'static str],
    pub danger: bool,
}

fn item(
    action: Action,
    label: &str,
    icon: &'static str,
    keys: &'static [&'static str],
) -> ActionItem {
    ActionItem {
        action,
        label: label.to_owned(),
        icon,
        keys,
        danger: false,
    }
}

fn danger(
    action: Action,
    label: &str,
    icon: &'static str,
    keys: &'static [&'static str],
) -> ActionItem {
    ActionItem {
        danger: true,
        ..item(action, label, icon, keys)
    }
}

impl Runner {
    /// What Enter does to the current item, as the footer and the actions panel say it.
    pub fn verb(self) -> &'static str {
        verb(&self.current.get())
    }

    /// The name the actions panel is headed with, and every action for `current`.
    pub fn actions(self, current: &Current) -> (String, Vec<ActionItem>) {
        let primary = |icon| item(Action::Primary, verb(current), icon, &["↵"]);
        match current.clone() {
            Current::Nothing => (String::new(), Vec::new()),
            Current::Answer(answer) => (
                answer.output,
                vec![
                    primary(lucide::COPY),
                    item(
                        Action::CopyExpression,
                        "Copy Expression",
                        lucide::SQUARE_FUNCTION,
                        &["Ctrl", "Shift", "C"],
                    ),
                ],
            ),
            Current::Entry(index) => {
                let entry = &ENTRIES[index];
                let favourite = if self.is_favourite(index) {
                    "Remove from Favourites"
                } else {
                    "Add to Favourites"
                };
                let favourite = item(
                    Action::Favourite,
                    favourite,
                    lucide::STAR,
                    &["Ctrl", "Shift", "F"],
                );
                let list = match entry.detail {
                    Detail::App { .. } => vec![
                        primary(lucide::APP_WINDOW),
                        item(
                            Action::NewWindow,
                            "Open in New Window",
                            lucide::SQUARE_PLUS,
                            &["Ctrl", "↵"],
                        ),
                        item(
                            Action::ShowInFiles,
                            "Show in Files",
                            lucide::FOLDER_OPEN,
                            &["Ctrl", "Shift", "O"],
                        ),
                        item(
                            Action::CopyName,
                            "Copy Name",
                            lucide::COPY,
                            &["Ctrl", "Shift", "C"],
                        ),
                        favourite,
                        danger(
                            Action::Quit,
                            "Quit Application",
                            lucide::POWER,
                            &["Ctrl", "Q"],
                        ),
                    ],
                    Detail::Command { .. } => vec![
                        primary(lucide::PLAY),
                        item(
                            Action::CopyName,
                            "Copy Name",
                            lucide::COPY,
                            &["Ctrl", "Shift", "C"],
                        ),
                        favourite,
                    ],
                    Detail::File { .. } => vec![
                        primary(lucide::FILE),
                        item(
                            Action::ShowInFiles,
                            "Show in Files",
                            lucide::FOLDER_OPEN,
                            &["Ctrl", "Shift", "O"],
                        ),
                        item(
                            Action::CopyPath,
                            "Copy Path",
                            lucide::COPY,
                            &["Ctrl", "Shift", "C"],
                        ),
                        item(
                            Action::CopyName,
                            "Copy File Name",
                            lucide::TYPE,
                            &["Ctrl", "Shift", "N"],
                        ),
                        favourite,
                    ],
                    Detail::Link { .. } => vec![
                        primary(lucide::EXTERNAL_LINK),
                        item(
                            Action::CopyLink,
                            "Copy URL",
                            lucide::LINK,
                            &["Ctrl", "Shift", "C"],
                        ),
                        favourite,
                    ],
                };
                (entry.title.to_owned(), list)
            }
            Current::Emoji(index) => (
                EMOJIS[index].name.to_owned(),
                vec![
                    primary(lucide::CLIPBOARD_PASTE),
                    item(
                        Action::CopyEmoji,
                        "Copy Emoji",
                        lucide::COPY,
                        &["Ctrl", "Shift", "C"],
                    ),
                    item(
                        Action::CopyCode,
                        "Copy Shortcode",
                        lucide::HASH,
                        &["Ctrl", "Shift", "S"],
                    ),
                    item(
                        Action::SkinTone,
                        "Change Skin Tone",
                        lucide::HAND,
                        &["Ctrl", "T"],
                    ),
                ],
            ),
            Current::Clip(clip) => {
                let pin = if clip.pinned {
                    "Unpin Entry"
                } else {
                    "Pin Entry"
                };
                (
                    clip.title(),
                    vec![
                        primary(lucide::CLIPBOARD_PASTE),
                        item(
                            Action::CopyClip,
                            "Copy to Clipboard",
                            lucide::COPY,
                            &["Ctrl", "↵"],
                        ),
                        item(Action::Pin, pin, lucide::PIN, &["Ctrl", "Shift", "P"]),
                        danger(
                            Action::Delete,
                            "Delete Entry",
                            lucide::TRASH_2,
                            &["Ctrl", "Delete"],
                        ),
                        danger(
                            Action::ClearUnpinned,
                            "Delete All Unpinned",
                            lucide::TRASH,
                            &["Ctrl", "Shift", "Delete"],
                        ),
                    ],
                )
            }
        }
    }

    /// Runs the action whose shortcut this key press is, if the current item has one.
    pub fn run_shortcut(self, ev: &EventCx<'_, events::KeyDown>) -> bool {
        let (_, list) = self.actions(&self.current.get_untracked());
        let found = list
            .iter()
            .find(|a| a.keys.len() > 1 && pressed(a.keys, ev));
        if let Some(found) = found {
            self.run(found.action);
        }
        found.is_some()
    }
}

/// What Enter does to `current`.
fn verb(current: &Current) -> &'static str {
    match current {
        Current::Nothing => "Open",
        Current::Answer(_) => "Copy Answer",
        Current::Entry(entry) => ENTRIES[*entry].verb(),
        Current::Emoji(_) => "Paste Emoji",
        Current::Clip(_) => "Paste to Firefox",
    }
}

/// Whether the key press is the shortcut `keys` spells: `["Ctrl", "Shift", "C"]`.
fn pressed(keys: &[&str], ev: &EventCx<'_, events::KeyDown>) -> bool {
    let (mods, key) = keys.split_at(keys.len() - 1);
    let wants = |name: &str| mods.contains(&name);
    if wants("Ctrl") != ev.modifiers.control() || wants("Shift") != ev.modifiers.shift() {
        return false;
    }
    match (key[0], &ev.key) {
        ("↵", Key::Named(NamedKey::Enter)) => true,
        ("Delete", Key::Named(NamedKey::Delete)) => true,
        (name, key) => key.as_str().is_some_and(|k| k.eq_ignore_ascii_case(name)),
    }
}
