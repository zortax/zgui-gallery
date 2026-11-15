use std::collections::HashMap;
use std::sync::Arc;

use super::data::{AUTHORS, Author, Seed};
use super::diff::FileDiff;
use super::time;

/// One commit. Its files are shared, so cloning a commit to show it costs nothing.
#[derive(Clone, PartialEq, Debug)]
pub struct Commit {
    /// Forty hex digits.
    pub hash: String,
    pub parents: Vec<String>,
    pub author: u8,
    /// Minutes since 1970.
    pub time: i64,
    pub subject: String,
    pub body: String,
    pub files: Arc<[Arc<FileDiff>]>,
}

impl Commit {
    pub fn short(&self) -> &str {
        &self.hash[..7]
    }

    pub fn author(&self) -> &'static Author {
        &AUTHORS[usize::from(self.author)]
    }

    pub fn is_merge(&self) -> bool {
        self.parents.len() > 1
    }

    pub fn added(&self) -> usize {
        self.files.iter().map(|f| f.added()).sum()
    }

    pub fn removed(&self) -> usize {
        self.files.iter().map(|f| f.removed()).sum()
    }
}

/// A content hash as git would print it: forty hex digits, the same for the same content.
pub fn object_hash(parts: &[&str]) -> String {
    let mut out = String::with_capacity(40);
    let mut state: u64 = 0xcbf2_9ce4_8422_2325;
    for round in 0u64..3 {
        for part in parts {
            for byte in part.bytes().chain([0]) {
                state ^= u64::from(byte) ^ round;
                state = state.wrapping_mul(0x0100_0000_01b3);
            }
        }
        out.push_str(&format!("{state:016x}"));
    }
    out.truncate(40);
    out
}

/// Builds commits from seeds, newest first, resolving each parent key through `known` and adding
/// each new commit's key to it.
pub fn from_seeds<'a>(
    seeds: impl DoubleEndedIterator<Item = &'a Seed>,
    known: &mut HashMap<&'static str, String>,
) -> Vec<Commit> {
    // Parents come after their children, so hash from the oldest up.
    let mut built: Vec<Commit> = Vec::new();
    for seed in seeds.rev() {
        let parents: Vec<String> = seed.parents.iter().map(|p| known[p].clone()).collect();
        let hash = object_hash(&[seed.subject, seed.when, &parents.join(" ")]);
        known.insert(seed.key, hash.clone());
        built.push(Commit {
            hash,
            parents,
            author: seed.author,
            time: time::parse(seed.when),
            subject: seed.subject.to_owned(),
            body: seed.body.to_owned(),
            files: FileDiff::parse_patch(seed.diff)
                .into_iter()
                .map(Arc::new)
                .collect(),
        });
    }
    built.reverse();
    built
}
