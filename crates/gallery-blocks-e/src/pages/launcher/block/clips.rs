use super::data::{CLIPS, ClipKind};
use super::fuzzy::fuzzy;
use super::results::{HEAD, Placed, ROW};

/// One entry in the clipboard history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    pub id: u32,
    pub kind: ClipKind,
    pub content: String,
    pub caption: String,
    pub source: String,
    /// Minutes since it was copied.
    pub age: u32,
    pub pinned: bool,
}

impl Clip {
    pub fn seeds() -> Vec<Self> {
        CLIPS
            .iter()
            .zip(1..)
            .map(|(seed, id)| Self {
                id,
                kind: seed.kind,
                content: seed.content.to_owned(),
                caption: seed.caption.to_owned(),
                source: seed.source.to_owned(),
                age: seed.age,
                pinned: seed.pinned,
            })
            .collect()
    }

    /// What its row says: a link's page title, the first line of a text, a file name or a
    /// colour's hex code.
    pub fn title(&self) -> String {
        match self.kind {
            ClipKind::Link if !self.caption.is_empty() => self.caption.clone(),
            _ => self.content.lines().next().unwrap_or_default().to_owned(),
        }
    }

    pub fn group(&self) -> ClipGroup {
        if self.pinned {
            ClipGroup::Pinned
        } else if self.age < 1_440 {
            ClipGroup::Today
        } else {
            ClipGroup::Earlier
        }
    }
}

/// Which kinds the history shows, as the filter above it chooses.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ClipFilter {
    All,
    Only(ClipKind),
}

impl ClipFilter {
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Only(ClipKind::Text),
        Self::Only(ClipKind::Link),
        Self::Only(ClipKind::Image),
        Self::Only(ClipKind::Color),
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Only(ClipKind::Text) => "text",
            Self::Only(ClipKind::Link) => "link",
            Self::Only(ClipKind::Image) => "image",
            Self::Only(ClipKind::Color) => "color",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Only(ClipKind::Text) => "Text",
            Self::Only(ClipKind::Link) => "Links",
            Self::Only(ClipKind::Image) => "Images",
            Self::Only(ClipKind::Color) => "Colors",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|f| f.key() == key)
            .unwrap_or(Self::All)
    }

    fn admits(self, kind: ClipKind) -> bool {
        self == Self::All || self == Self::Only(kind)
    }
}

/// The headings the history is grouped under.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ClipGroup {
    Pinned,
    Today,
    Earlier,
}

impl ClipGroup {
    pub const ALL: [Self; 3] = [Self::Pinned, Self::Today, Self::Earlier];

    pub fn title(self) -> &'static str {
        match self {
            Self::Pinned => "Pinned",
            Self::Today => "Today",
            Self::Earlier => "Earlier",
        }
    }
}

/// Where every clip and heading of the history goes for one filter and query.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipLayout {
    pub rows: Vec<(u32, Placed)>,
    pub heads: [Option<f32>; 3],
    /// Clip ids, top to bottom.
    pub order: Vec<u32>,
    pub starts: Vec<usize>,
    pub height: f32,
}

impl ClipLayout {
    pub fn place(&self, id: u32) -> Option<&Placed> {
        self.rows.iter().find(|(i, _)| *i == id).map(|(_, p)| p)
    }
}

/// Lays the history out: pinned clips, then today's, then older ones, newest first in each.
pub fn arrange_clips(clips: &[Clip], filter: ClipFilter, query: &str) -> ClipLayout {
    let query = query.trim();
    let mut layout = ClipLayout::default();
    let mut y = 0.0;
    for (g, group) in ClipGroup::ALL.into_iter().enumerate() {
        let mut found: Vec<(&Clip, Vec<usize>)> = clips
            .iter()
            .filter(|c| c.group() == group && filter.admits(c.kind))
            .filter_map(|c| {
                if query.is_empty() {
                    return Some((c, Vec::new()));
                }
                let title = c.title();
                fuzzy(query, &title)
                    .map(|m| (c, m.hits))
                    .or_else(|| fuzzy(query, &c.content).map(|_| (c, Vec::new())))
            })
            .collect();
        if found.is_empty() {
            continue;
        }
        found.sort_by_key(|(c, _)| c.age);
        layout.heads[g] = Some(y);
        y += HEAD;
        layout.starts.push(layout.order.len());
        for (clip, hits) in found {
            layout.rows.push((clip.id, Placed { y, hits }));
            layout.order.push(clip.id);
            y += ROW;
        }
    }
    layout.height = y;
    layout
}
