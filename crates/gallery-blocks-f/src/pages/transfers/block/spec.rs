use super::data::{Kind, Seed, TRACKERS, Via};

/// One file of a transfer, and the pieces it spans.
#[derive(Clone, Debug)]
pub struct FileSpec {
    pub path: String,
    pub bytes: u64,
    /// The first and last piece that hold any of it.
    pub first: usize,
    pub last: usize,
}

/// What never changes about a transfer: what it is, where it comes from and how it is cut into
/// pieces.
#[derive(Clone, Debug)]
pub struct Spec {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    /// The tracker's index in [`TRACKERS`], for a torrent.
    pub tracker: Option<usize>,
    /// The web server a plain download comes from; `None` for a torrent.
    pub host: Option<String>,
    /// The size of one piece, in bytes. A plain download is cut into blocks the same way.
    pub piece: u64,
    pub files: Vec<FileSpec>,
    /// The info hash of a torrent, or the URL of a download.
    pub source: String,
    pub created: String,
    pub comment: String,
    pub save_path: String,
    pub added: String,
    /// A typical download and upload rate, in bytes per second.
    pub speed: f64,
    pub upload: f64,
}

impl Spec {
    pub fn from_seed(id: u32, seed: &Seed) -> Self {
        let files = seed.files.iter().map(|f| (f.path.to_owned(), f.bytes));
        Self {
            id,
            name: seed.name.to_owned(),
            kind: seed.kind,
            tracker: match seed.via {
                Via::Torrent(t) => Some(t),
                Via::Http(_) => None,
            },
            host: match seed.via {
                Via::Torrent(_) => None,
                Via::Http(host) => Some(host.to_owned()),
            },
            piece: seed.piece,
            files: lay_out(files, seed.piece),
            source: seed.source.to_owned(),
            created: seed.created.to_owned(),
            comment: seed.comment.to_owned(),
            save_path: seed.save_path.to_owned(),
            added: seed.added.to_owned(),
            speed: seed.speed * 1024.0,
            upload: seed.upload * 1024.0,
        }
    }

    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|f| f.bytes).sum()
    }

    pub fn pieces(&self) -> usize {
        self.bytes().div_ceil(self.piece) as usize
    }

    pub fn http(&self) -> bool {
        self.host.is_some()
    }

    /// Where the data comes from: the tracker, or the web server.
    pub fn origin(&self) -> &str {
        match (&self.host, self.tracker) {
            (Some(host), _) => host,
            (None, Some(t)) => TRACKERS[t],
            (None, None) => "",
        }
    }

    /// What Copy puts on the clipboard: a magnet link, or the URL.
    pub fn link(&self) -> String {
        if self.http() {
            return self.source.clone();
        }
        let name: String = self
            .name
            .chars()
            .map(|c| if c == ' ' { '+' } else { c })
            .collect();
        let mut link = format!("magnet:?xt=urn:btih:{}&dn={name}", self.source);
        if let Some(t) = self.tracker.filter(|t| TRACKERS[*t] != "Trackerless") {
            link.push_str(&format!("&tr=https://{}/announce", TRACKERS[t]));
        }
        link
    }
}

/// Places files one after another in the stream of pieces.
pub fn lay_out(files: impl Iterator<Item = (String, u64)>, piece: u64) -> Vec<FileSpec> {
    let mut at = 0;
    files
        .map(|(path, bytes)| {
            let first = (at / piece) as usize;
            at += bytes;
            let last = ((at.saturating_sub(1)) / piece) as usize;
            FileSpec {
                path,
                bytes,
                first,
                last: last.max(first),
            }
        })
        .collect()
}
