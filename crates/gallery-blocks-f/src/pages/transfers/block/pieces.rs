use super::rng::Rng;

/// Where one piece is.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Piece {
    Missing,
    /// Arriving, or left half-done by a pause.
    Partial,
    Have,
}

/// The pieces of one transfer, and the ones in flight.
///
/// A torrent asks for pieces in a shuffled order, the way rarest-first spreads a download over
/// the whole file. A plain download opens a few connections that each fetch one stretch of the
/// file from its start, so its pieces fill in as bands.
#[derive(Clone, Debug)]
pub struct Pieces {
    pub state: Vec<Piece>,
    /// Pieces of files set to Skip are not wanted.
    pub wanted: Vec<bool>,
    /// The pieces in flight, with how much of each has arrived.
    pub active: Vec<(usize, f64)>,
    order: Vec<usize>,
    cursor: usize,
    lanes: usize,
}

impl Pieces {
    pub fn torrent(count: usize, lanes: usize, rng: &mut Rng) -> Self {
        let mut order: Vec<usize> = (0..count).collect();
        for i in (1..count).rev() {
            order.swap(i, rng.below(i + 1));
        }
        Self::new(order, lanes)
    }

    pub fn segmented(count: usize, lanes: usize) -> Self {
        let stretch = count.div_ceil(lanes);
        let order = (0..stretch)
            .flat_map(|step| (0..lanes).map(move |lane| lane * stretch + step))
            .filter(|&piece| piece < count)
            .collect();
        Self::new(order, lanes)
    }

    fn new(order: Vec<usize>, lanes: usize) -> Self {
        let count = order.len();
        Self {
            state: vec![Piece::Missing; count],
            wanted: vec![true; count],
            active: Vec::new(),
            order,
            cursor: 0,
            lanes,
        }
    }

    /// Marks the first `fraction` of the pieces, in download order, as there already, with the
    /// next few in flight.
    pub fn fill(&mut self, fraction: f64, rng: &mut Rng) {
        let done = (fraction * self.order.len() as f64).round() as usize;
        for &piece in &self.order[..done.min(self.order.len())] {
            self.state[piece] = Piece::Have;
        }
        self.cursor = done;
        if fraction > 0.0 && fraction < 1.0 {
            self.refill();
            for slot in &mut self.active {
                slot.1 = rng.range(0.05, 0.9);
            }
        }
    }

    /// Brings in `amount` pieces' worth of data, shared between the pieces in flight.
    pub fn feed(&mut self, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        self.refill();
        if self.active.is_empty() {
            return;
        }
        let share = amount / self.active.len() as f64;
        for lane in 0..self.active.len() {
            let mut left = share;
            while let Some(slot) = self.active.get_mut(lane) {
                let need = 1.0 - slot.1;
                if left < need {
                    slot.1 += left;
                    break;
                }
                left -= need;
                self.state[slot.0] = Piece::Have;
                match self.next_missing() {
                    Some(piece) => {
                        self.state[piece] = Piece::Partial;
                        self.active[lane] = (piece, 0.0);
                    }
                    None => {
                        self.active[lane].1 = -1.0;
                        break;
                    }
                }
            }
        }
        self.active.retain(|slot| slot.1 >= 0.0);
    }

    /// Takes up new pieces until every lane has one.
    fn refill(&mut self) {
        while self.active.len() < self.lanes {
            let Some(piece) = self.next_missing() else {
                break;
            };
            self.state[piece] = Piece::Partial;
            self.active.push((piece, 0.0));
        }
    }

    fn next_missing(&mut self) -> Option<usize> {
        while let Some(&piece) = self.order.get(self.cursor) {
            self.cursor += 1;
            if self.wanted[piece] && self.state[piece] == Piece::Missing {
                return Some(piece);
            }
        }
        None
    }

    /// Changes which pieces are wanted. Pieces in flight that no longer are dropped, and what
    /// had arrived of them with them.
    pub fn set_wanted(&mut self, wanted: Vec<bool>) {
        self.wanted = wanted;
        for &(piece, _) in &self.active {
            if !self.wanted[piece] {
                self.state[piece] = Piece::Missing;
            }
        }
        let wanted = &self.wanted;
        self.active.retain(|(piece, _)| wanted[*piece]);
        self.cursor = 0;
    }

    pub fn wanted_count(&self) -> usize {
        self.wanted.iter().filter(|w| **w).count()
    }

    /// How much of what is wanted is there, from 0 to 1, counting pieces in flight by the
    /// share of them that has arrived.
    pub fn progress(&self) -> f64 {
        let wanted = self.wanted_count();
        if wanted == 0 {
            return 1.0;
        }
        let have = (0..self.state.len())
            .filter(|&i| self.wanted[i] && self.state[i] == Piece::Have)
            .count() as f64;
        let partial: f64 = self.active.iter().map(|(_, f)| f.clamp(0.0, 1.0)).sum();
        ((have + partial) / wanted as f64).min(1.0)
    }

    /// The share of the pieces from `first` to `last` that are there.
    pub fn span(&self, first: usize, last: usize) -> f64 {
        let count = last + 1 - first;
        let have = self.state[first..=last]
            .iter()
            .filter(|p| **p == Piece::Have)
            .count();
        have as f64 / count as f64
    }

    /// Whether every wanted piece is there.
    pub fn done(&self) -> bool {
        self.state
            .iter()
            .zip(&self.wanted)
            .all(|(p, w)| !w || *p == Piece::Have)
    }

    pub fn have(&self) -> usize {
        self.state.iter().filter(|p| **p == Piece::Have).count()
    }
}
