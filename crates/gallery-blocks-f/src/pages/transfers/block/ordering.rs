use std::cmp::Ordering;

use gallery_kit::icons::lucide;

use super::data::{Kind, State};
use super::swarm::Swarm;
use super::transfer::Transfer;

/// A column of the transfer list.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Column {
    Queue,
    Name,
    Size,
    Progress,
    Speed,
    Eta,
    Peers,
    Ratio,
}

impl Column {
    pub const ALL: [Column; 8] = [
        Column::Queue,
        Column::Name,
        Column::Size,
        Column::Progress,
        Column::Speed,
        Column::Eta,
        Column::Peers,
        Column::Ratio,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Column::Queue => "#",
            Column::Name => "Name",
            Column::Size => "Size",
            Column::Progress => "Progress",
            Column::Speed => "Speed",
            Column::Eta => "ETA",
            Column::Peers => "Peers",
            Column::Ratio => "Ratio",
        }
    }

    /// What a reader hears for the column.
    pub fn title(self) -> &'static str {
        match self {
            Column::Queue => "Queue position",
            Column::Speed => "Download and upload rate",
            Column::Eta => "Time left",
            Column::Peers => "Seeds and peers",
            other => other.label(),
        }
    }

    /// The column's name in the stylesheet, which gives it its width.
    pub fn key(self) -> &'static str {
        match self {
            Column::Queue => "queue",
            Column::Name => "name",
            Column::Size => "size",
            Column::Progress => "progress",
            Column::Speed => "speed",
            Column::Eta => "eta",
            Column::Peers => "peers",
            Column::Ratio => "ratio",
        }
    }

    /// Words sort A to Z when first chosen, the queue from its head, and amounts largest first.
    pub fn descending_first(self) -> bool {
        !matches!(self, Column::Queue | Column::Name | Column::Eta)
    }
}

/// Which column the list is sorted by, and which way.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Sort {
    pub column: Column,
    pub descending: bool,
}

/// The status filters of the sidebar.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Status {
    All,
    Downloading,
    Seeding,
    Completed,
    Paused,
    Errored,
}

impl Status {
    pub const ALL: [Status; 6] = [
        Status::All,
        Status::Downloading,
        Status::Seeding,
        Status::Completed,
        Status::Paused,
        Status::Errored,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Status::All => "All",
            Status::Downloading => "Downloading",
            Status::Seeding => "Seeding",
            Status::Completed => "Completed",
            Status::Paused => "Paused",
            Status::Errored => "Errored",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Status::All => lucide::LAYERS,
            Status::Downloading => lucide::ARROW_DOWN_TO_LINE,
            Status::Seeding => lucide::ARROW_UP_FROM_LINE,
            Status::Completed => lucide::CIRCLE_CHECK,
            Status::Paused => lucide::CIRCLE_PAUSE,
            Status::Errored => lucide::CIRCLE_ALERT,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Status::All => "all",
            Status::Downloading => "downloading",
            Status::Seeding => "seeding",
            Status::Completed => "completed",
            Status::Paused => "paused",
            Status::Errored => "errored",
        }
    }

    /// Whether a transfer in `state` is listed. Finished transfers count as completed whether
    /// they seed or not, and a download waiting in the queue or being checked still counts as
    /// downloading.
    pub fn matches(self, transfer: &Transfer) -> bool {
        let state = transfer.state;
        match self {
            Status::All => true,
            Status::Downloading => {
                matches!(state, State::Downloading | State::Queued)
                    || (state == State::Checking && !transfer.complete())
            }
            Status::Seeding => state == State::Seeding,
            Status::Completed => matches!(state, State::Seeding | State::Completed),
            Status::Paused => state == State::Paused,
            Status::Errored => state == State::Error,
        }
    }
}

/// What decides which transfers are listed: a status, a category, a tracker and a search,
/// all of which must match.
pub struct Filter<'a> {
    pub status: Status,
    pub category: Option<Kind>,
    pub tracker: Option<usize>,
    pub query: &'a str,
}

impl Filter<'_> {
    pub fn matches(&self, t: &Transfer) -> bool {
        let query = self.query.trim().to_lowercase();
        !t.removed
            && self.status.matches(t)
            && self.category.is_none_or(|k| t.spec.kind == k)
            && self.tracker.is_none_or(|i| t.spec.tracker == Some(i))
            && (query.is_empty() || t.spec.name.to_lowercase().contains(&query))
    }
}

/// The value a column shows, as something to compare, so two rows that read the same never
/// trade places.
fn shown(swarm: &Swarm, t: &Transfer, column: Column) -> i64 {
    let rate = |b: f64| {
        let kib = b / 1024.0;
        if kib < 999.5 {
            kib.round() as i64
        } else {
            (kib / 102.4).round() as i64 * 100
        }
    };
    match column {
        Column::Queue => swarm.position(t.spec.id).map_or(i64::MAX, |p| p as i64),
        Column::Name => 0,
        Column::Size => t.wanted_bytes() as i64,
        Column::Progress => (t.progress() * 1000.0).floor() as i64,
        // By download first; transfers that download nothing go by what they upload.
        Column::Speed => rate(t.down) * 100_000 + rate(t.up),
        Column::Eta => t.eta().map_or(i64::MAX, |s| s.round() as i64),
        Column::Peers => {
            let (seeds, peers) = t.seeds_and_peers();
            (seeds * 1000 + peers) as i64
        }
        Column::Ratio => (t.ratio() * 100.0).round() as i64,
    }
}

fn compare(swarm: &Swarm, sort: Sort, a: &Transfer, b: &Transfer) -> Ordering {
    let order = match sort.column {
        Column::Name => a.spec.name.to_lowercase().cmp(&b.spec.name.to_lowercase()),
        column => shown(swarm, a, column).cmp(&shown(swarm, b, column)),
    };
    let order = if sort.descending {
        order.reverse()
    } else {
        order
    };
    order.then(a.spec.id.cmp(&b.spec.id))
}

/// The IDs of the listed transfers, in order.
pub fn arrange(swarm: &Swarm, sort: Sort, filter: &Filter<'_>) -> Vec<u32> {
    let mut listed: Vec<&Transfer> = swarm
        .transfers
        .iter()
        .filter(|t| filter.matches(t))
        .collect();
    listed.sort_by(|a, b| compare(swarm, sort, a, b));
    listed.into_iter().map(|t| t.spec.id).collect()
}
