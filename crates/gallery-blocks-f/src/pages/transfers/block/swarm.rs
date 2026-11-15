use std::f64::consts::TAU;

use super::data::{FREE_SPACE, HISTORY, MAX_ACTIVE, QUEUE, SEEDS, State};
use super::limits::Limits;
use super::peers;
use super::rng::Rng;
use super::transfer::Transfer;

/// Every transfer, the queue they wait in, and the client's view of the network and the disk.
#[derive(Clone, Debug)]
pub struct Swarm {
    /// In the order they were added. Removed ones stay, marked, so their rows can fade out.
    pub transfers: Vec<Transfer>,
    /// Unfinished transfers by ID, in the order they may start.
    pub queue: Vec<u32>,
    pub tick: u64,
    /// Nodes in the DHT routing table.
    pub dht: u32,
    /// Free space on the download disk, in bytes.
    pub free: f64,
    pub(super) rng: Rng,
}

impl Swarm {
    pub fn new(limits: Limits) -> Self {
        let mut rng = Rng::new(0x7ea5_17e5);
        let transfers = SEEDS
            .iter()
            .enumerate()
            .map(|(i, seed)| Transfer::from_seed(i as u32 + 1, seed, &mut rng))
            .collect();
        let mut swarm = Self {
            transfers,
            queue: QUEUE.iter().map(|&i| i as u32 + 1).collect(),
            tick: 0,
            dht: 412,
            free: FREE_SPACE,
            rng,
        };
        swarm.warm_up(limits);
        swarm
    }

    pub fn get(&self, id: u32) -> Option<&Transfer> {
        self.transfers.iter().find(|t| t.spec.id == id)
    }

    pub(super) fn get_mut(&mut self, id: u32) -> Option<&mut Transfer> {
        self.transfers.iter_mut().find(|t| t.spec.id == id)
    }

    /// The transfers still in the list.
    pub fn listed(&self) -> impl Iterator<Item = &Transfer> {
        self.transfers.iter().filter(|t| !t.removed)
    }

    /// A transfer's place in the queue, counting from 1.
    pub fn position(&self, id: u32) -> Option<usize> {
        self.queue.iter().position(|q| *q == id).map(|at| at + 1)
    }

    pub fn total_down(&self) -> f64 {
        self.listed().map(|t| t.down).sum()
    }

    pub fn total_up(&self) -> f64 {
        self.listed().map(|t| t.up).sum()
    }

    /// The last minute of rates, made up so the graphs open full rather than empty.
    fn warm_up(&mut self, limits: Limits) {
        for step in 0..HISTORY {
            let t = step as f64 - HISTORY as f64;
            self.share(t, limits);
            for transfer in &mut self.transfers {
                record(transfer);
            }
        }
        for transfer in &mut self.transfers {
            let (down, up) = (transfer.down, transfer.up);
            peers::step(&mut transfer.peers, down, up, &mut self.rng);
        }
    }

    /// One second passes.
    pub fn step(&mut self, limits: Limits) {
        self.tick += 1;
        let t = self.tick as f64;
        self.advance_checks();
        self.share(t, limits);
        for i in 0..self.transfers.len() {
            let transfer = &mut self.transfers[i];
            if transfer.removed {
                continue;
            }
            let arrived = transfer.down;
            transfer.pieces.feed(arrived / transfer.spec.piece as f64);
            transfer.downloaded += arrived;
            transfer.uploaded += transfer.up;
            self.free = (self.free - arrived).max(0.0);
            let (down, up) = (transfer.down, transfer.up);
            peers::step(&mut transfer.peers, down, up, &mut self.rng);
            record(transfer);
            if transfer.state == State::Downloading && transfer.complete() {
                self.finish(i);
            }
        }
        self.schedule();
        let wander = self.rng.range(-6.0, 6.4);
        self.dht = (f64::from(self.dht) + wander).clamp(360.0, 470.0) as u32;
    }

    /// Works out what each transfer would like to move this second, then shares the global
    /// limits out by priority, so together they never go over them.
    fn share(&mut self, t: f64, limits: Limits) {
        let mut wants = Vec::with_capacity(self.transfers.len());
        let mut gives = Vec::with_capacity(self.transfers.len());
        for (i, transfer) in self.transfers.iter().enumerate() {
            let (r, s) = (self.rng.next(), self.rng.next());
            let live = !transfer.removed;
            let down = live && transfer.state == State::Downloading;
            let up = live
                && !transfer.spec.http()
                && matches!(transfer.state, State::Downloading | State::Seeding);
            // What is on offer eases in from what moved last second, the way a TCP window
            // opens and closes.
            wants.push(if down {
                0.55 * transfer.down + 0.45 * breathe(transfer.spec.speed, i, t, r)
            } else {
                0.0
            });
            gives.push(if up {
                0.6 * transfer.up + 0.4 * breathe(transfer.spec.upload, i + 7, t, s)
            } else {
                0.0
            });
        }
        let weights: Vec<f64> = self.transfers.iter().map(|t| t.priority.weight()).collect();
        let downs = fair(&wants, &weights, limits.down_bytes());
        let ups = fair(&gives, &weights, limits.up_bytes());
        for (transfer, (down, up)) in self.transfers.iter_mut().zip(downs.into_iter().zip(ups)) {
            transfer.down = down;
            transfer.up = up;
        }
    }

    /// Checks move on. A finished check queues the download, or lets it seed when nothing is
    /// missing.
    fn advance_checks(&mut self) {
        for i in 0..self.transfers.len() {
            let transfer = &mut self.transfers[i];
            if transfer.removed || transfer.state != State::Checking {
                continue;
            }
            transfer.check += 0.024;
            if transfer.check < 1.0 {
                continue;
            }
            transfer.check = 0.0;
            if transfer.complete() {
                self.finish(i);
            } else {
                transfer.state = State::Queued;
            }
        }
    }

    /// A download has every piece it wants: a torrent goes on to seed, a plain download is done.
    fn finish(&mut self, i: usize) {
        let transfer = &mut self.transfers[i];
        let id = transfer.spec.id;
        transfer.forced = false;
        if transfer.spec.http() {
            transfer.state = State::Completed;
        } else {
            transfer.state = State::Seeding;
            transfer.peers = peers::swarm(transfer.reach, true, &mut self.rng);
        }
        self.queue.retain(|q| *q != id);
    }

    /// Starts queued downloads while there is room, in queue order, and queues any running
    /// past the limit. Force-started downloads neither count nor wait.
    pub(super) fn schedule(&mut self) {
        let mut active = 0;
        for at in 0..self.queue.len() {
            let id = self.queue[at];
            let Some(transfer) = self.transfers.iter_mut().find(|t| t.spec.id == id) else {
                continue;
            };
            if transfer.removed || transfer.forced {
                continue;
            }
            match transfer.state {
                State::Downloading if active >= MAX_ACTIVE => {
                    transfer.state = State::Queued;
                    transfer.peers.clear();
                }
                State::Downloading => active += 1,
                State::Queued if active < MAX_ACTIVE => {
                    transfer.state = State::Downloading;
                    transfer.connect(&mut self.rng);
                    active += 1;
                }
                _ => {}
            }
        }
    }
}

/// A rate that breathes: each transfer at its own pace, with noise on top, never quite zero.
fn breathe(typical: f64, i: usize, t: f64, noise: f64) -> f64 {
    let period = 11.0 + (i * 7 % 17) as f64;
    let wave = (t * TAU / period + i as f64).sin();
    typical * (1.0 + 0.28 * wave + 0.35 * (noise - 0.5)).max(0.08)
}

/// Shares `limit` out over what each one wants, in proportion to its weight. What one does not
/// need goes to the others.
fn fair(wants: &[f64], weights: &[f64], limit: Option<f64>) -> Vec<f64> {
    let total: f64 = wants.iter().sum();
    let Some(limit) = limit.filter(|l| *l < total) else {
        return wants.to_vec();
    };
    let mut given = vec![0.0; wants.len()];
    let mut left = limit;
    for _ in 0..4 {
        let open: f64 = (0..wants.len())
            .filter(|&i| given[i] < wants[i])
            .map(|i| weights[i])
            .sum();
        if open <= 0.0 || left <= 1.0 {
            break;
        }
        let round = left;
        for i in 0..wants.len() {
            if given[i] < wants[i] {
                let add = (round * weights[i] / open).min(wants[i] - given[i]);
                given[i] += add;
                left -= add;
            }
        }
    }
    given
}

/// Adds the newest rates to the history and drops the oldest.
fn record(transfer: &mut Transfer) {
    transfer.downs.pop_front();
    transfer.downs.push_back(transfer.down);
    transfer.ups.pop_front();
    transfer.ups.push_back(transfer.up);
}
