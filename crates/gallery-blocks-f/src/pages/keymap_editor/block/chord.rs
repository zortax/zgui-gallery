//! Keystrokes and keybindings: what is stored, how it is written by hand, and how it reads.

use zgui::prelude::*;
use zgui::vocab::KeyEvent;

use super::layout;

/// The modifiers in the order a keybinding is written, with the name each is shown by.
pub const MODIFIERS: [(Modifiers, &str); 4] = [
    (Modifiers::CONTROL, "Ctrl"),
    (Modifiers::SHIFT, "Shift"),
    (Modifiers::ALT, "Alt"),
    (Modifiers::META, "Super"),
];

/// One press: the modifiers held and the key, by position (`"KeyK"`).
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Stroke {
    pub mods: Modifiers,
    pub key: &'static str,
}

impl Stroke {
    /// The press a key event describes, or `None` for a modifier pressed on its own, which is
    /// not a stroke yet but the start of one.
    pub fn from_event(event: &KeyEvent, mods: Modifiers) -> Option<Self> {
        if event.key.is_modifier() {
            return None;
        }
        let key = layout::code_of(event)?;
        Some(Self { mods, key })
    }

    /// `ctrl+shift+p`.
    pub fn parse(text: &str) -> Option<Self> {
        let (held, token) = text.rsplit_once('+').unwrap_or(("", text));
        let mut mods = Modifiers::NONE;
        for part in held.split('+').filter(|p| !p.is_empty()) {
            mods |= match part {
                "ctrl" => Modifiers::CONTROL,
                "shift" => Modifiers::SHIFT,
                "alt" => Modifiers::ALT,
                "super" | "meta" => Modifiers::META,
                _ => return None,
            };
        }
        Some(Self {
            mods,
            key: layout::code_of_token(token)?,
        })
    }

    /// What goes on each keycap chip: the modifiers, then the key.
    pub fn caps(self) -> Vec<&'static str> {
        MODIFIERS
            .iter()
            .filter(|(m, _)| self.mods.contains(*m))
            .map(|(_, name)| *name)
            .chain([layout::name(self.key)])
            .collect()
    }

    /// `Ctrl+Shift+P`.
    pub fn text(self) -> String {
        self.caps().join("+")
    }
}

/// A keybinding: one stroke, or two pressed in turn (`Ctrl+K Ctrl+S`).
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Chord {
    pub first: Stroke,
    pub second: Option<Stroke>,
}

impl Chord {
    /// `ctrl+k ctrl+s`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut strokes = text.split_whitespace().map(Stroke::parse);
        let first = strokes.next()??;
        let second = strokes.next().map(|s| s.ok_or(())).transpose().ok()?;
        Some(Self { first, second })
    }

    pub fn from_strokes(strokes: &[Stroke]) -> Option<Self> {
        Some(Self {
            first: *strokes.first()?,
            second: strokes.get(1).copied(),
        })
    }

    pub fn strokes(self) -> impl Iterator<Item = Stroke> {
        std::iter::once(self.first).chain(self.second)
    }

    /// `Ctrl+K Ctrl+S`.
    pub fn text(self) -> String {
        self.strokes()
            .map(Stroke::text)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Whether these strokes, pressed so far, could still become this chord.
    pub fn starts_with(self, strokes: &[Stroke]) -> bool {
        match strokes {
            [] => true,
            [first] => self.first == *first,
            [first, second] => self.first == *first && self.second == Some(*second),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_reads_back() {
        let chord = Chord::parse("ctrl+k ctrl+shift+s").unwrap();
        assert_eq!(chord.text(), "Ctrl+K Ctrl+Shift+S");
        assert_eq!(Chord::parse("ctrl+`").unwrap().text(), "Ctrl+`");
        assert_eq!(
            Chord::parse("shift+alt+down").unwrap().text(),
            "Shift+Alt+Down"
        );
        assert_eq!(Chord::parse("ctrl+=").unwrap().first.key, "Equal");
        assert!(Chord::parse("ctrl+nothing").is_none());
    }
}
