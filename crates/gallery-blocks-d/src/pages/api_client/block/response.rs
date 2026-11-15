/// How long each phase of one exchange took, in milliseconds, in the order they happen.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Timing {
    pub dns: f32,
    pub connect: f32,
    pub tls: f32,
    pub send: f32,
    pub wait: f32,
    pub download: f32,
}

impl Timing {
    pub fn total(&self) -> f32 {
        self.dns + self.connect + self.tls + self.send + self.wait + self.download
    }

    /// The phases with their names, for the waterfall.
    pub fn phases(&self) -> [(&'static str, f32); 6] {
        [
            ("DNS lookup", self.dns),
            ("TCP connect", self.connect),
            ("TLS handshake", self.tls),
            ("Request sent", self.send),
            ("Waiting (TTFB)", self.wait),
            ("Content download", self.download),
        ]
    }
}

/// A cookie the server set.
#[derive(Clone, PartialEq, Debug)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub expires: String,
    pub http_only: bool,
    pub secure: bool,
}

/// One answer, as the client received it.
#[derive(Clone, PartialEq, Debug)]
pub struct Response {
    pub status: u16,
    pub reason: &'static str,
    pub headers: Vec<(String, String)>,
    pub cookies: Vec<Cookie>,
    /// The body as it came over the wire: one line of JSON, or nothing.
    pub body: String,
    pub timing: Timing,
    pub remote: String,
    pub protocol: &'static str,
    pub tls: Option<&'static str>,
    pub reused: bool,
}

impl Response {
    pub fn time_ms(&self) -> u32 {
        self.timing.total().round() as u32
    }

    /// The tone of the status badge: `ok`, `redirect`, `client` or `server`.
    pub fn tone(&self) -> &'static str {
        tone(self.status)
    }

    pub fn status_text(&self) -> String {
        format!("{} {}", self.status, self.reason)
    }

    pub fn size(&self) -> usize {
        self.body.len()
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

pub fn tone(status: u16) -> &'static str {
    match status {
        200..=299 => "ok",
        300..=399 => "redirect",
        400..=499 => "client",
        _ => "server",
    }
}

/// `412 ms`, `1,204 ms`.
pub fn millis(ms: u32) -> String {
    if ms >= 1000 {
        format!("{},{:03} ms", ms / 1000, ms % 1000)
    } else {
        format!("{ms} ms")
    }
}

/// `318 B`, `2.41 KB`, `1.20 MB`, always two decimals above a kilobyte.
pub fn bytes(n: usize) -> String {
    match n {
        0..=999 => format!("{n} B"),
        1_000..=999_999 => format!("{:.2} KB", n as f64 / 1024.0),
        _ => format!("{:.2} MB", n as f64 / (1024.0 * 1024.0)),
    }
}
