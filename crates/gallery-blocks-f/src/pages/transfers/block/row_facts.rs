use super::data::State;
use super::format;
use super::transfer::{Priority, Transfer};

/// What one row shows, already formatted. A row's memo compares it with the last one, so a row
/// whose text did not change is not touched.
#[derive(Clone, PartialEq, Debug)]
pub struct RowFacts {
    pub state: State,
    pub label: String,
    pub priority: Priority,
    pub queue: String,
    pub size: (String, &'static str),
    /// The bar's fill from 0 to 1, in thousandths, and the percentage it reads.
    pub fill: u32,
    pub percent: String,
    /// `None` reads "—": the direction does not apply now.
    pub down: Option<(String, &'static str)>,
    pub up: Option<(String, &'static str)>,
    pub eta: String,
    pub peers: String,
    pub ratio: String,
}

impl RowFacts {
    pub fn of(t: &Transfer, position: Option<usize>) -> Self {
        let checking = t.state == State::Checking;
        let share = if checking { t.check } else { t.progress() };
        let torrent = !t.spec.http();
        let label = if t.forced {
            format!("[F] {}", t.state.label())
        } else {
            t.state.label().to_owned()
        };
        let (seeds, peers) = t.seeds_and_peers();
        let connected = torrent && !t.peers.is_empty();
        Self {
            state: t.state,
            label,
            priority: t.priority,
            queue: position.map_or_else(|| "—".to_owned(), |p| p.to_string()),
            size: format::size(t.wanted_bytes()),
            fill: (share * 1000.0).floor() as u32,
            percent: format::percent(share),
            down: (t.state == State::Downloading).then(|| format::rate(t.down)),
            up: (torrent && matches!(t.state, State::Downloading | State::Seeding))
                .then(|| format::rate(t.up)),
            eta: match t.state {
                State::Seeding | State::Completed => "—".to_owned(),
                _ => format::eta(t.eta()),
            },
            peers: if connected {
                format!("{seeds} / {peers}")
            } else {
                "—".to_owned()
            },
            ratio: if torrent {
                format::ratio(t.ratio())
            } else {
                "—".to_owned()
            },
        }
    }
}
