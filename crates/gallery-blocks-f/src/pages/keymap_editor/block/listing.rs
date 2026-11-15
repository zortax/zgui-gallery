//! What the table lists and what the keyboard shows: both worked out from the rows and the
//! search, filters and sort.

use std::collections::HashMap;

use zgui::prelude::*;

use super::chord::{Chord, Stroke};
use super::fuzzy::fuzzy;
use super::keymap::Keymap;
use super::model::{Category, Row, SortKey, Source};

/// The rows the table shows, in order, and what the search matched in each title.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Listing {
    pub order: Vec<u32>,
    /// Where each listed row is.
    pub at: HashMap<u32, usize>,
    pub hits: HashMap<u32, Vec<usize>>,
    /// How many listed rows have a keybinding.
    pub bound: usize,
}

/// What one key of the drawn keyboard does under the modifiers being looked at.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Tint {
    /// The category of the first command it runs on its own.
    pub category: Option<Category>,
    /// Whether it begins two-stroke keybindings (Ctrl+K in Ctrl+K Ctrl+S).
    pub prefix: bool,
}
/// The modifiers the toolbar's toggles name.
pub fn mods_of(names: &[String]) -> Modifiers {
    names.iter().fold(Modifiers::NONE, |m, name| {
        m | match name.as_str() {
            "ctrl" => Modifiers::CONTROL,
            "shift" => Modifiers::SHIFT,
            "alt" => Modifiers::ALT,
            "super" => Modifiers::META,
            _ => Modifiers::NONE,
        }
    })
}

/// The toggle's name for a modifier.
pub fn mod_name(m: Modifiers) -> &'static str {
    if m == Modifiers::CONTROL {
        "ctrl"
    } else if m == Modifiers::SHIFT {
        "shift"
    } else if m == Modifiers::ALT {
        "alt"
    } else {
        "super"
    }
}

/// What narrows the table.
pub struct Filter {
    pub text: Option<String>,
    pub keys: Option<Vec<Stroke>>,
    pub mods: Modifiers,
    pub user_only: bool,
}

pub fn list(rows: &[Row], filter: &Filter, (by, ascending): (SortKey, bool)) -> Listing {
    let mut hits = HashMap::new();
    let mut shown: Vec<&Row> = rows
        .iter()
        .filter(|row| !filter.user_only || row.source == Source::User)
        .filter(|row| {
            filter.mods.is_empty() || row.chord.is_some_and(|c| c.first.mods == filter.mods)
        })
        .filter(|row| match &filter.keys {
            Some(keys) if !keys.is_empty() => row.chord.is_some_and(|c| c.starts_with(keys)),
            _ => true,
        })
        .filter(|row| {
            let Some(query) = filter.text.as_deref().filter(|q| !q.trim().is_empty()) else {
                return true;
            };
            let command = Keymap::command(row);
            if let Some(found) = fuzzy(query, command.title) {
                hits.insert(row.id, found.hits);
                return true;
            }
            // A query may also name the category, the identifier or the context, alone or
            // together with words of the title.
            let other = format!(
                "{} {} {} {}",
                command.title,
                command.category.name(),
                command.id,
                row.when
            );
            fuzzy(query, &other).is_some()
        })
        .collect();
    shown.sort_by(|a, b| {
        let (ca, cb) = (Keymap::command(a), Keymap::command(b));
        let order = match by {
            SortKey::Command => ca.title.cmp(cb.title).then(ca.id.cmp(cb.id)),
            SortKey::Keybinding => (a.chord.is_none(), a.chord.map(Chord::text))
                .cmp(&(b.chord.is_none(), b.chord.map(Chord::text))),
            SortKey::When => (a.when.is_empty(), a.when).cmp(&(b.when.is_empty(), b.when)),
            SortKey::Source => (a.source, ca.title).cmp(&(b.source, cb.title)),
        };
        let order = if ascending { order } else { order.reverse() };
        order.then(a.id.cmp(&b.id))
    });
    let order: Vec<u32> = shown.iter().map(|r| r.id).collect();
    Listing {
        at: order.iter().enumerate().map(|(i, id)| (*id, i)).collect(),
        bound: shown.iter().filter(|r| r.chord.is_some()).count(),
        order,
        hits,
    }
}

pub fn tint(rows: &[Row], layer: Modifiers) -> HashMap<&'static str, Tint> {
    let mut out: HashMap<&'static str, Tint> = HashMap::new();
    for row in rows {
        let Some(chord) = row.chord.filter(|c| c.first.mods == layer) else {
            continue;
        };
        let entry = out.entry(chord.first.key).or_insert(Tint {
            category: None,
            prefix: false,
        });
        if chord.second.is_some() {
            entry.prefix = true;
        } else if entry.category.is_none() {
            entry.category = Some(Keymap::command(row).category);
        }
    }
    out
}
