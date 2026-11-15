use super::data::{CLIENTS, COUNTRIES, LINKS};
use super::rng::Rng;

/// One peer of a torrent.
#[derive(Clone, Debug, PartialEq)]
pub struct Peer {
    /// The country code its flag is drawn from.
    pub country: &'static str,
    /// Its IP address and port, which is what tells two peers apart.
    pub address: String,
    pub client: &'static str,
    pub link: &'static str,
    /// How much of the torrent it has, from 0 to 1.
    pub progress: f64,
    /// What it sends us and what we send it, in bytes per second.
    pub down: f64,
    pub up: f64,
    /// How fast its connection is, relative to the others.
    weight: f64,
}

impl Peer {
    pub fn seed(&self) -> bool {
        self.progress >= 1.0
    }
}

/// The peers a torrent is connected to. Some are seeds, unless we are seeding ourselves: then
/// every peer is still downloading.
pub fn swarm(count: usize, seeding: bool, rng: &mut Rng) -> Vec<Peer> {
    (0..count)
        .map(|_| {
            let seed = !seeding && rng.next() < 0.45;
            let port = if rng.next() < 0.4 {
                51_413
            } else {
                6_881 + rng.below(40_000) as u16
            };
            Peer {
                country: COUNTRIES[rng.below(COUNTRIES.len())],
                address: format!(
                    "{}.{}.{}.{}:{port}",
                    [31, 46, 78, 84, 91, 109, 176, 185, 193, 212][rng.below(10)],
                    rng.below(254) + 1,
                    rng.below(254) + 1,
                    rng.below(253) + 2,
                ),
                client: CLIENTS[rng.below(CLIENTS.len())],
                link: LINKS[rng.below(LINKS.len())],
                progress: if seed { 1.0 } else { rng.range(0.02, 0.97) },
                down: 0.0,
                up: 0.0,
                weight: rng.range(0.15, 1.0).powi(2),
            }
        })
        .collect()
}

/// One second passes: the torrent's rates are shared out over its peers by how fast each one
/// is, and peers that are still downloading get further.
pub fn step(peers: &mut [Peer], down: f64, up: f64, rng: &mut Rng) {
    let giving: f64 = peers
        .iter()
        .filter(|p| p.progress > 0.3)
        .map(|p| p.weight)
        .sum();
    let taking: f64 = peers.iter().filter(|p| !p.seed()).map(|p| p.weight).sum();
    for peer in peers.iter_mut() {
        let jitter = rng.range(0.6, 1.4);
        peer.down = if peer.progress > 0.3 && giving > 0.0 {
            down * peer.weight / giving * jitter
        } else {
            0.0
        };
        peer.up = if !peer.seed() && taking > 0.0 {
            up * peer.weight / taking * jitter
        } else {
            0.0
        };
        if !peer.seed() {
            peer.progress = (peer.progress + rng.range(0.0, 0.004) * peer.weight).min(1.0);
        }
    }
}
