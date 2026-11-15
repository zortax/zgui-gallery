use super::data::{BOOT_LOCAL_US, HOST, SOURCES, Source};

/// A syslog priority, the levels journald files every line under.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Level {
    Debug,
    Info,
    Notice,
    Warning,
    Error,
    Critical,
}

impl Level {
    /// In the order the filter lists them, least severe first.
    pub const ALL: [Level; 6] = [
        Level::Debug,
        Level::Info,
        Level::Notice,
        Level::Warning,
        Level::Error,
        Level::Critical,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The level's bit in a filter mask.
    pub fn bit(self) -> u8 {
        1 << self.index()
    }

    pub fn key(self) -> &'static str {
        match self {
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Notice => "notice",
            Level::Warning => "warning",
            Level::Error => "error",
            Level::Critical => "critical",
        }
    }

    pub fn from_key(key: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|level| level.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Level::Debug => "Debug",
            Level::Info => "Info",
            Level::Notice => "Notice",
            Level::Warning => "Warning",
            Level::Error => "Error",
            Level::Critical => "Critical",
        }
    }

    /// The short form the chip in each row shows.
    pub fn chip(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Notice => "NOTICE",
            Level::Warning => "WARN",
            Level::Error => "ERROR",
            Level::Critical => "CRIT",
        }
    }

    /// `PRIORITY`, as syslog numbers it.
    pub fn priority(self) -> u8 {
        7 - self.index() as u8
    }
}

/// One journal entry. Everything else journald records is derived from its source.
#[derive(Clone, Debug)]
pub struct Line {
    /// Microseconds since boot.
    pub us: u64,
    pub source: u8,
    pub level: Level,
    pub pid: u32,
    /// Which template the message came from, for its `MESSAGE_ID`; `None` for boot messages.
    pub template: Option<u16>,
    pub message: String,
}

impl Line {
    pub fn source(&self) -> &'static Source {
        &SOURCES[usize::from(self.source)]
    }

    /// `14:37:02.481`, the time of day the list shows.
    pub fn clock(&self) -> String {
        clock(self.us, true)
    }

    /// The line as `journalctl` prints it, which is what Copy puts on the clipboard.
    pub fn short(&self) -> String {
        let who = match self.pid {
            0 => self.source().name.to_owned(),
            pid => format!("{}[{pid}]", self.source().name),
        };
        format!(
            "Oct 17 {} {HOST} {who}: {}",
            clock(self.us, false),
            self.message
        )
    }
}

/// The local time of day `us` after boot, with or without milliseconds.
pub fn clock(us: u64, millis: bool) -> String {
    let local = BOOT_LOCAL_US + us;
    let secs = local / 1_000_000;
    let (h, m, s) = (secs / 3600 % 24, secs / 60 % 60, secs % 60);
    if millis {
        format!("{h:02}:{m:02}:{s:02}.{:03}", local / 1000 % 1000)
    } else {
        format!("{h:02}:{m:02}:{s:02}")
    }
}

/// `12,345`.
pub fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
