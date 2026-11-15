use std::ops::Range;

use zgui::prelude::*;

use super::data::{ENVIRONMENTS, EnvDef, START_ENV};

/// The environment requests are sent in, and what its variables stand for.
#[derive(Clone, Copy)]
pub struct Env {
    pub active: RwSignal<usize, LocalStorage>,
}

/// What a `{{name}}` stands for in one environment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lookup {
    Value(&'static str),
    /// Declared, but left empty here.
    Unset,
    /// No environment declares it.
    Unknown,
}

impl Env {
    pub fn new() -> Self {
        Self {
            active: RwSignal::new_local(START_ENV),
        }
    }

    /// The active environment. Tracked.
    pub fn def(self) -> &'static EnvDef {
        &ENVIRONMENTS[self.active.get()]
    }

    pub fn def_untracked(self) -> &'static EnvDef {
        &ENVIRONMENTS[self.active.get_untracked()]
    }

    /// What `name` stands for in the active environment. Tracked.
    pub fn lookup(self, name: &str) -> Lookup {
        lookup(self.def(), name)
    }
}

pub fn lookup(env: &EnvDef, name: &str) -> Lookup {
    match env.vars.iter().find(|(n, _)| *n == name) {
        Some((_, "")) => Lookup::Unset,
        Some((_, value)) => Lookup::Value(value),
        None => Lookup::Unknown,
    }
}

pub fn resolve(env: &EnvDef, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (range, name) in variables(text) {
        out.push_str(&text[last..range.start]);
        match lookup(env, name) {
            Lookup::Value(value) => out.push_str(value),
            Lookup::Unset => {}
            Lookup::Unknown => out.push_str(&text[range.clone()]),
        }
        last = range.end;
    }
    out.push_str(&text[last..]);
    out
}

/// Every `{{name}}` in `text`: the bytes it covers and the name inside.
pub fn variables(text: &str) -> Vec<(Range<usize>, &str)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(open) = text[from..].find("{{").map(|i| from + i) {
        let Some(close) = text[open + 2..].find("}}").map(|i| open + 2 + i) else {
            break;
        };
        let name = text[open + 2..close].trim();
        let plain = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if plain {
            found.push((open..close + 2, name));
        }
        from = close + 2;
    }
    found
}
