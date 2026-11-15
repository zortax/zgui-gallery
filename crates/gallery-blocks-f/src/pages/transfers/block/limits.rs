use super::format;

/// The rates a limit can be set to, in KiB/s, slowest first. The slider's last stop is no limit.
pub const STEPS: [f64; 11] = [
    64.0, 128.0, 256.0, 512.0, 1_024.0, 2_048.0, 4_096.0, 8_192.0, 16_384.0, 32_768.0, 0.0,
];

/// The alternative limits, for when the connection is needed for something else.
pub const ALT_DOWN: f64 = 2_048.0;
pub const ALT_UP: f64 = 512.0;

/// The global speed limits, as positions on the sliders, and whether the alternative limits
/// are on instead.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Limits {
    pub down: f64,
    pub up: f64,
    pub alt: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            down: 10.0,
            up: 6.0,
            alt: false,
        }
    }
}

impl Limits {
    /// The limit in force one way, in KiB/s; 0 is none.
    pub fn kib(self, upload: bool) -> f64 {
        match (self.alt, upload) {
            (true, false) => ALT_DOWN,
            (true, true) => ALT_UP,
            (false, false) => step(self.down),
            (false, true) => step(self.up),
        }
    }

    /// The download limit in force, in bytes per second; `None` for none.
    pub fn down_bytes(self) -> Option<f64> {
        bytes(self.kib(false))
    }

    pub fn up_bytes(self) -> Option<f64> {
        bytes(self.kib(true))
    }
}

/// The rate at a slider position, in KiB/s; 0 is no limit.
pub fn step(position: f64) -> f64 {
    STEPS[(position.round().max(0.0) as usize).min(STEPS.len() - 1)]
}

fn bytes(kib: f64) -> Option<f64> {
    (kib > 0.0).then_some(kib * 1024.0)
}

/// A limit as the popover and the status bar write it: `512 KiB/s`, `4 MiB/s`, `∞`.
pub fn label(kib: f64) -> String {
    if kib <= 0.0 {
        "∞".to_owned()
    } else {
        format::limit(kib)
    }
}
