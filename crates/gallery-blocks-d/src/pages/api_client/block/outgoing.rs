use super::method::Method;

/// A request as it goes out: every variable resolved, the auth turned into a header or a query
/// parameter, and the body as text. Plain data, so a worker thread can take it.
#[derive(Clone, PartialEq, Debug)]
pub struct Outgoing {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    /// The environment it was sent in, and that environment's credentials, which the simulated
    /// server checks against.
    pub env: usize,
    pub token: String,
    pub admin_key: String,
    /// The wall clock at sending, in seconds since the epoch.
    pub now: i64,
}

/// The parts of a URL the server routes on.
#[derive(Clone, PartialEq, Debug)]
pub struct Target {
    pub secure: bool,
    pub host: String,
    pub path: String,
    pub query: Vec<(String, String)>,
}

impl Outgoing {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn target(&self) -> Option<Target> {
        let (secure, rest) = if let Some(rest) = self.url.strip_prefix("https://") {
            (true, rest)
        } else {
            (false, self.url.strip_prefix("http://")?)
        };
        let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let (path, query) = split_query(path);
        Some(Target {
            secure,
            host: host.to_owned(),
            path: path.to_owned(),
            query: query_pairs(query),
        })
    }
}

/// `"/a?b=1"` → `("/a", "b=1")`.
pub fn split_query(url: &str) -> (&str, &str) {
    match url.find('?') {
        Some(at) => (&url[..at], &url[at + 1..]),
        None => (url, ""),
    }
}

/// `b=1&c=a%26b` → `[("b", "1"), ("c", "a&b")]`.
pub fn query_pairs(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (k, v) = part.split_once('=').unwrap_or((part, ""));
            (decode(k), decode(v))
        })
        .collect()
}

/// `key=value`, with what would end or split the pair escaped: `&`, `#`, `%`, `+`, spaces, and
/// `=` in the key. Everything else, `{{variables}}` included, is written as it is.
pub fn query_pair(key: &str, value: &str) -> String {
    let key = encode(key, "=");
    if value.is_empty() {
        key
    } else {
        format!("{key}={}", encode(value, ""))
    }
}

fn encode(text: &str, also: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '&' | '#' | '%' | '+' | ' ') || also.contains(c) {
            out.push_str(&format!("%{:02X}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

/// Undoes `%XX` escapes. A `%` that starts no escape is kept as it is.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .filter(|h| h.iter().all(u8::is_ascii_hexdigit))
            .and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Standard base64 with padding, for `Authorization: Basic`.
pub fn base64(input: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(TABLE[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
