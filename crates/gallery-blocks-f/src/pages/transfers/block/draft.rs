use super::data::{CATEGORIES, Kind, TRACKERS};
use super::rng::Rng;
use super::spec::{Spec, lay_out};
use super::swarm::Swarm;

/// A transfer that can be added: what the pasted text says about it.
#[derive(Clone, PartialEq, Debug)]
pub struct Draft {
    pub name: String,
    pub kind: Kind,
    pub tracker: Option<usize>,
    pub host: Option<String>,
    pub source: String,
}

impl Draft {
    /// What the message line says about a good draft.
    pub fn summary(&self) -> String {
        match &self.host {
            Some(host) => format!("“{}” from {host}, over HTTPS", self.name),
            None => {
                let peers = match self.tracker.map(|t| TRACKERS[t]) {
                    Some("Trackerless") | None => "peers from the DHT".to_owned(),
                    Some(tracker) => format!("peers from {tracker}"),
                };
                format!("“{}”, info hash {}…, {peers}", self.name, &self.source[..8])
            }
        }
    }

    /// The transfer to add. Its size is not known until it is fetched, so the simulation makes
    /// one up from the hash, and cuts it into 600 to 1,500 pieces.
    pub fn into_spec(self, category: &str) -> Spec {
        let mut rng = Rng::new(hash(&self.source, 7));
        let bytes = (rng.range(120.0, 3_400.0) * 1_048_576.0) as u64;
        let mut piece = 16_384;
        while bytes / piece > 1_500 {
            piece *= 2;
        }
        let kind = category
            .parse::<usize>()
            .ok()
            .and_then(|i| CATEGORIES.get(i))
            .map_or(self.kind, |(kind, _)| *kind);
        let http = self.host.is_some();
        Spec {
            id: 0,
            files: lay_out(std::iter::once((self.name.clone(), bytes)), piece),
            name: self.name,
            kind,
            tracker: self.tracker,
            host: self.host,
            piece,
            source: self.source,
            created: if http {
                "Not known until it is fetched"
            } else {
                "In the torrent's metadata"
            }
            .to_owned(),
            comment: String::new(),
            save_path: "~/Downloads".to_owned(),
            added: "17 Oct 2026, just now".to_owned(),
            speed: rng.range(1_500.0, 7_000.0) * 1024.0,
            upload: if http {
                0.0
            } else {
                rng.range(120.0, 600.0) * 1024.0
            },
        }
    }
}

/// Reads what was pasted: a magnet link, an http(s) URL or the path of a .torrent file.
/// Nothing yet is `Ok(None)`; anything that cannot be added says why.
pub fn parse(text: &str, swarm: &Swarm) -> Result<Option<Draft>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let draft = if let Some(query) = text.strip_prefix("magnet:?") {
        magnet(query)?
    } else if text.starts_with("https://") || text.starts_with("http://") {
        web(text)?
    } else if text.to_lowercase().ends_with(".torrent") {
        torrent_file(text)?
    } else {
        return Err("That is not a magnet link, a web address or a .torrent file.".to_owned());
    };
    let same = |s: &str| s.eq_ignore_ascii_case(&draft.source);
    if let Some(t) = swarm.listed().find(|t| same(&t.spec.source)) {
        return Err(format!(
            "This is already in the list, as “{}”.",
            t.spec.name
        ));
    }
    Ok(Some(draft))
}

fn magnet(query: &str) -> Result<Draft, String> {
    let params: Vec<(&str, &str)> = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .collect();
    let param = |key: &str| params.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let hash = param("xt")
        .and_then(|xt| xt.strip_prefix("urn:btih:"))
        .ok_or("A magnet link needs an info hash: xt=urn:btih:…")?;
    let hex = hash.len() == 40 && hash.chars().all(|c| c.is_ascii_hexdigit());
    let base32 = hash.len() == 32
        && hash
            .chars()
            .all(|c| c.is_ascii_uppercase() || ('2'..='7').contains(&c));
    if !hex && !base32 {
        return Err("The info hash should be 40 hexadecimal or 32 base32 characters.".to_owned());
    }
    let name = param("dn")
        .map(decode)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| format!("Torrent {}", &hash[..8]));
    let tracker = param("tr").and_then(|tr| TRACKERS.iter().position(|t| tr.contains(t)));
    Ok(Draft {
        kind: guess(&name, false),
        name,
        tracker: tracker.or(Some(TRACKERS.len() - 1)),
        host: None,
        source: hash.to_lowercase(),
    })
}

fn web(url: &str) -> Result<Draft, String> {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if !host.contains('.') {
        return Err("The address needs a host name, such as download.example.org.".to_owned());
    }
    let file = path.split(['?', '#']).next().unwrap_or("");
    let name = decode(file.rsplit('/').next().unwrap_or(""));
    if !name.contains('.') {
        return Err("The address does not end in a file name to save it as.".to_owned());
    }
    Ok(Draft {
        kind: guess(&name, true),
        name,
        tracker: None,
        host: Some(host.to_owned()),
        source: url.to_owned(),
    })
}

/// A .torrent file holds its info hash; the simulation makes one up from the path.
fn torrent_file(path: &str) -> Result<Draft, String> {
    let file = path.rsplit('/').next().unwrap_or(path);
    let name = file[..file.len() - ".torrent".len()].to_owned();
    if name.is_empty() {
        return Err("The path should end in the torrent's file name.".to_owned());
    }
    let source = (0..40)
        .map(|i| char::from_digit((hash(path, i * 131) % 16) as u32, 16).unwrap_or('0'))
        .collect();
    Ok(Draft {
        kind: guess(&name, false),
        name,
        tracker: Some(4),
        host: None,
        source,
    })
}

/// A number made from some text, the same every time.
fn hash(text: &str, start: u64) -> u64 {
    text.bytes()
        .fold(start, |h, b| h.wrapping_mul(31).wrapping_add(u64::from(b)))
}

/// What kind of thing a file name suggests.
fn guess(name: &str, http: bool) -> Kind {
    let name = name.to_lowercase();
    let ends = |exts: &[&str]| exts.iter().any(|e| name.ends_with(e));
    if ends(&[".iso", ".img"]) {
        Kind::Iso
    } else if ends(&[".mp3", ".opus", ".ogg", ".m4a"]) {
        Kind::Podcast
    } else if ends(&[".mp4", ".mkv", ".webm"]) {
        Kind::Video
    } else if ends(&[".csv", ".parquet", ".pbf", ".bz2", ".jsonl"]) {
        Kind::Dataset
    } else if http {
        Kind::Software
    } else {
        Kind::Iso
    }
}

/// Undoes the escaping of a URL: `%20` and `+` become spaces.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let escaped = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok());
                match escaped {
                    Some(b) => {
                        out.push(b);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
