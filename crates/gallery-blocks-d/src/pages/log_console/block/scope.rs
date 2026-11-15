use super::data::{Kind, SOURCES};

/// Every level but debug, which is what a log viewer shows until asked for more.
pub const DEFAULT_LEVELS: u8 = 0b11_1110;
pub const ALL_LEVELS: u8 = 0b11_1111;

/// Which sources the list shows.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Scope {
    All,
    /// Every source of one kind: all the applications, say.
    Kind(Kind),
    One(u8),
}

impl Scope {
    pub fn admits(self, source: u8) -> bool {
        match self {
            Scope::All => true,
            Scope::Kind(kind) => SOURCES[usize::from(source)].kind == kind,
            Scope::One(one) => one == source,
        }
    }
}

/// How far back the list reaches.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Range {
    Quarter,
    Hour,
    Boot,
}

impl Range {
    pub const ALL: [Range; 3] = [Range::Quarter, Range::Hour, Range::Boot];

    pub fn key(self) -> &'static str {
        match self {
            Range::Quarter => "15m",
            Range::Hour => "1h",
            Range::Boot => "boot",
        }
    }

    pub fn from_key(key: &str) -> Option<Range> {
        Range::ALL.into_iter().find(|range| range.key() == key)
    }

    pub fn span(self) -> Option<u64> {
        match self {
            Range::Quarter => Some(15 * 60_000_000),
            Range::Hour => Some(60 * 60_000_000),
            Range::Boot => None,
        }
    }
}
