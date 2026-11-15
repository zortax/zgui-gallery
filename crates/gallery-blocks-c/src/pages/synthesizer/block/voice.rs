use super::envelope::Adsr;

/// A note that is sounding.
#[derive(Copy, Clone, Debug)]
pub struct Voice {
    pub note: u8,
    pub velocity: f64,
    /// Seconds since the note started.
    pub age: f64,
    /// Its age when it was let go.
    pub released_at: Option<f64>,
}

impl Voice {
    /// The level of an envelope for this voice, or `None` once it has died away.
    pub fn level(&self, adsr: Adsr) -> Option<f64> {
        match self.released_at {
            None => Some(adsr.held(self.age)),
            Some(at) => adsr.released(self.age - at, adsr.held(at)),
        }
    }

    /// Where the voice is along an envelope's drawing.
    pub fn head(&self, adsr: Adsr) -> Option<(f64, f64)> {
        let release = self.released_at.map(|at| (self.age - at, adsr.held(at)));
        adsr.head(self.age, release)
    }
}
