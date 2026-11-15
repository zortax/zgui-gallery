use std::collections::VecDeque;
use std::rc::Rc;

use super::data::{HISTORY, Seed, State};
use super::peers::{self, Peer};
use super::pieces::{Piece, Pieces};
use super::rng::Rng;
use super::spec::Spec;

/// How much bandwidth a transfer gets when there is not enough for all.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Priority {
    Low,
    Normal,
    High,
}

impl Priority {
    pub fn key(self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Normal => "normal",
            Priority::High => "high",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "low" => Priority::Low,
            "high" => Priority::High,
            _ => Priority::Normal,
        }
    }

    pub fn weight(self) -> f64 {
        match self {
            Priority::Low => 0.5,
            Priority::Normal => 1.0,
            Priority::High => 2.0,
        }
    }
}

/// Whether a file is downloaded, and how eagerly.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum FilePriority {
    Skip,
    Normal,
    High,
}

impl FilePriority {
    pub fn key(self) -> &'static str {
        match self {
            FilePriority::Skip => "skip",
            FilePriority::Normal => "normal",
            FilePriority::High => "high",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "skip" => FilePriority::Skip,
            "high" => FilePriority::High,
            _ => FilePriority::Normal,
        }
    }
}

/// One transfer as it is now.
#[derive(Clone, Debug)]
pub struct Transfer {
    pub spec: Rc<Spec>,
    pub state: State,
    /// Started by hand, past the queue's limit.
    pub forced: bool,
    pub priority: Priority,
    /// Removed from the list; its row fades out where it was.
    pub removed: bool,
    pub pieces: Pieces,
    pub files: Vec<FilePriority>,
    /// The rates now, in bytes per second, and over the last minute.
    pub down: f64,
    pub up: f64,
    pub downs: VecDeque<f64>,
    pub ups: VecDeque<f64>,
    /// Everything received and sent so far, in bytes, which the ratio compares.
    pub downloaded: f64,
    pub uploaded: f64,
    /// How far a check has got, from 0 to 1.
    pub check: f64,
    pub peers: Vec<Peer>,
    pub error: Option<String>,
    /// How many peers it keeps when it is running.
    pub reach: usize,
}

impl Transfer {
    pub fn from_seed(id: u32, seed: &Seed, rng: &mut Rng) -> Self {
        let spec = Rc::new(Spec::from_seed(id, seed));
        let mut transfer = Self::new(spec, seed.state, seed.peers, rng);
        transfer.pieces.fill(seed.progress, rng);
        transfer.downloaded = transfer.done_bytes();
        transfer.uploaded = seed.ratio * transfer.downloaded;
        transfer.priority = if seed.high {
            Priority::High
        } else {
            Priority::Normal
        };
        transfer.error = seed.error.map(str::to_owned);
        if seed.state == State::Checking {
            transfer.check = 0.41;
        }
        if matches!(transfer.state, State::Downloading | State::Seeding) {
            transfer.connect(rng);
        }
        transfer
    }

    pub fn new(spec: Rc<Spec>, state: State, reach: usize, rng: &mut Rng) -> Self {
        let count = spec.pieces();
        let pieces = if spec.http() {
            Pieces::segmented(count, 8)
        } else {
            Pieces::torrent(count, (2 + reach / 3).min(8), rng)
        };
        Self {
            files: vec![FilePriority::Normal; spec.files.len()],
            spec,
            state,
            forced: false,
            priority: Priority::Normal,
            removed: false,
            pieces,
            down: 0.0,
            up: 0.0,
            downs: std::iter::repeat_n(0.0, HISTORY).collect(),
            ups: std::iter::repeat_n(0.0, HISTORY).collect(),
            downloaded: 0.0,
            uploaded: 0.0,
            check: 0.0,
            peers: Vec::new(),
            error: None,
            reach,
        }
    }

    /// Finds peers again after a start.
    pub fn connect(&mut self, rng: &mut Rng) {
        if !self.spec.http() && self.peers.is_empty() {
            self.peers = peers::swarm(self.reach, self.complete(), rng);
        }
    }

    pub fn progress(&self) -> f64 {
        self.pieces.progress()
    }

    pub fn complete(&self) -> bool {
        self.pieces.done()
    }

    /// The size of what is wanted, in bytes: files set to Skip do not count.
    pub fn wanted_bytes(&self) -> f64 {
        self.spec
            .files
            .iter()
            .zip(&self.files)
            .filter(|(_, p)| **p != FilePriority::Skip)
            .map(|(f, _)| f.bytes as f64)
            .sum()
    }

    pub fn done_bytes(&self) -> f64 {
        self.progress() * self.wanted_bytes()
    }

    /// Seconds until done at the average rate of the last few seconds; `None` when it would
    /// take forever.
    pub fn eta(&self) -> Option<f64> {
        if self.state != State::Downloading {
            return None;
        }
        let recent = self.downs.iter().rev().take(5).sum::<f64>() / 5.0;
        let left = self.wanted_bytes() - self.done_bytes();
        (recent > 512.0).then(|| left / recent)
    }

    pub fn ratio(&self) -> f64 {
        if self.downloaded > 0.0 {
            self.uploaded / self.downloaded
        } else {
            0.0
        }
    }

    /// Connected seeds and other peers.
    pub fn seeds_and_peers(&self) -> (usize, usize) {
        let seeds = self.peers.iter().filter(|p| p.seed()).count();
        (seeds, self.peers.len() - seeds)
    }

    /// How many whole copies the connected peers hold between them.
    pub fn availability(&self) -> f64 {
        self.peers.iter().map(|p| p.progress).sum()
    }

    /// The pieces in one state, as the pieces map draws them. While a check runs, pieces past
    /// it count as missing until they are checked.
    pub fn layer(&self, which: Piece, skipped: bool) -> Vec<u16> {
        let checked = (self.check * self.pieces.state.len() as f64) as usize;
        let checking = self.state == State::Checking;
        (0..self.pieces.state.len())
            .filter(|&i| {
                let wanted = self.pieces.wanted[i];
                if skipped {
                    return !wanted && self.pieces.state[i] != Piece::Have;
                }
                let state = match self.pieces.state[i] {
                    Piece::Have if checking && i >= checked => Piece::Missing,
                    state => state,
                };
                (wanted || state == Piece::Have) && state == which
            })
            .map(|i| i as u16)
            .collect()
    }
}
