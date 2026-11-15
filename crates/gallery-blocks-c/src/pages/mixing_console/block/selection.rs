//! Which strips are selected: a set of channel indices small enough to be one `Copy` value.

#[derive(Copy, Clone, PartialEq, Eq, Default, Debug)]
pub struct Selection(u16);

impl Selection {
    pub const NONE: Selection = Selection(0);

    pub fn only(channel: usize) -> Self {
        Selection(1 << channel)
    }

    /// Every channel from `a` to `b`, either way round.
    pub fn range(a: usize, b: usize) -> Self {
        let (from, to) = (a.min(b), a.max(b));
        Selection((from..=to).fold(0, |bits, at| bits | 1 << at))
    }

    pub fn contains(self, channel: usize) -> bool {
        self.0 & (1 << channel) != 0
    }

    pub fn toggled(self, channel: usize) -> Self {
        Selection(self.0 ^ (1 << channel))
    }

    pub fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn iter(self) -> impl Iterator<Item = usize> {
        (0..16).filter(move |at| self.contains(*at))
    }
}
