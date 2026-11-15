use super::kind::Kind;
use super::tree::{Id, Node, Tree};

/// A kilobyte, a megabyte and a gigabyte, in the decimal units disks are sold in.
pub const KB: f64 = 1e3;
pub const MB: f64 = 1e6;
pub const GB: f64 = 1e9;

/// A small seeded generator (SplitMix64), so every run builds the same disk.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number in `0..1`.
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A number between `low` and `high`, spread evenly on a log scale, the way file sizes are.
    pub fn size(&mut self, low: f64, high: f64) -> u64 {
        (low * (high / low).powf(self.unit())) as u64
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize % n.max(1)
    }

    pub fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }

    /// Hex digits, as in build hashes and cache keys.
    pub fn hex(&mut self, digits: usize) -> String {
        (0..digits)
            .map(|_| char::from(b"0123456789abcdef"[self.below(16)]))
            .collect()
    }
}

/// A node as the builder collects it, before the tree is put in scanning order.
struct Raw {
    name: String,
    children: Vec<usize>,
    folder: bool,
    bytes: u64,
    files: u32,
    kind: Kind,
}

/// Builds a tree from nested calls: `dir` opens a folder for the closure it runs.
pub struct Builder {
    raw: Vec<Raw>,
    open: Vec<usize>,
    pub rng: Rng,
}

impl Builder {
    pub fn new(seed: u64) -> Self {
        Self {
            raw: vec![Raw {
                name: String::new(),
                children: Vec::new(),
                folder: true,
                bytes: 0,
                files: 0,
                kind: Kind::Other,
            }],
            open: vec![0],
            rng: Rng::new(seed),
        }
    }

    fn push(&mut self, raw: Raw) -> usize {
        let index = self.raw.len();
        let parent = *self.open.last().unwrap_or(&0);
        self.raw.push(raw);
        self.raw[parent].children.push(index);
        index
    }

    pub fn dir(&mut self, name: impl Into<String>, fill: impl FnOnce(&mut Self)) {
        let index = self.push(Raw {
            name: name.into(),
            children: Vec::new(),
            folder: true,
            bytes: 0,
            files: 0,
            kind: Kind::Other,
        });
        self.open.push(index);
        fill(self);
        self.open.pop();
    }

    pub fn file(&mut self, name: impl Into<String>, bytes: f64, kind: Kind) {
        self.push(Raw {
            name: name.into(),
            children: Vec::new(),
            folder: false,
            bytes: bytes as u64,
            files: 1,
            kind,
        });
    }

    /// Files whose names and sizes are known.
    pub fn files(&mut self, files: &[(&str, f64, Kind)]) {
        for &(name, bytes, kind) in files {
            self.file(name, bytes, kind);
        }
    }

    /// One entry for the many small files of a folder: `count` of them, `bytes` in all.
    pub fn rest(&mut self, count: u32, bytes: f64, kind: Kind) {
        self.push(Raw {
            name: format!("{} smaller files", super::format::count(u64::from(count))),
            children: Vec::new(),
            folder: false,
            bytes: bytes as u64,
            files: count,
            kind,
        });
    }

    /// The small files of a folder, between `low` and `high` of them, `bytes` in all.
    pub fn some(&mut self, low: f64, high: f64, bytes: f64, kind: Kind) {
        let count = self.rng.size(low, high) as u32;
        self.rest(count, bytes, kind);
    }

    /// The small files of a folder, with their number and total size drawn from ranges.
    pub fn some_sized(&mut self, count: (f64, f64), bytes: (f64, f64), kind: Kind) {
        let total = self.rng.size(bytes.0, bytes.1) as f64;
        self.some(count.0, count.1, total, kind);
    }

    /// `count` files named by `name`, each between `low` and `high` bytes.
    pub fn many(
        &mut self,
        count: usize,
        low: f64,
        high: f64,
        kind: Kind,
        mut name: impl FnMut(&mut Rng, usize) -> String,
    ) {
        for i in 0..count {
            let file = name(&mut self.rng, i);
            let bytes = self.rng.size(low, high) as f64;
            self.file(file, bytes, kind);
        }
    }

    /// Puts every folder's entries in name order, numbers the nodes depth first, and gives each
    /// folder the kind that fills most of it.
    pub fn finish(mut self, mount: &'static str) -> Tree {
        let mut nodes = Vec::with_capacity(self.raw.len());
        let mut stack = vec![(0usize, None::<Id>)];
        while let Some((index, parent)) = stack.pop() {
            let id = nodes.len() as Id;
            let mut children = std::mem::take(&mut self.raw[index].children);
            // Dot files first, then by name without regard to case, as `ls` sorts.
            children.sort_by_key(|&c| self.raw[c].name.to_lowercase());
            let raw = &self.raw[index];
            nodes.push(Node {
                name: raw.name.clone(),
                parent,
                children: Vec::new(),
                folder: raw.folder,
                bytes: raw.bytes,
                files: raw.files,
                kind: raw.kind,
                end: 0,
            });
            if let Some(parent) = parent {
                nodes[parent as usize].children.push(id);
            }
            for &child in children.iter().rev() {
                stack.push((child, Some(id)));
            }
        }
        let n = nodes.len();
        let mut weight = vec![[0u64; Kind::ALL.len()]; n];
        let mut end: Vec<Id> = (1..=n as Id).collect();
        for i in (0..n).rev() {
            if !nodes[i].folder {
                weight[i][nodes[i].kind as usize] += nodes[i].bytes;
            } else if let Some(most) = (0..Kind::ALL.len()).max_by_key(|&k| weight[i][k]) {
                nodes[i].kind = Kind::ALL[most];
            }
            if let Some(parent) = nodes[i].parent {
                let p = parent as usize;
                end[p] = end[p].max(end[i]);
                let mine = weight[i];
                for (sum, bytes) in weight[p].iter_mut().zip(mine) {
                    *sum += bytes;
                }
            }
        }
        for (node, end) in nodes.iter_mut().zip(end) {
            node.end = end;
        }
        Tree { nodes, mount }
    }
}
