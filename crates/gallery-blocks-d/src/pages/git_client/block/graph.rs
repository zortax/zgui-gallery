//! Lanes for the commit graph, worked out once per history and drawn one row at a time.
//!
//! Walking newest to oldest, each lane waits for one commit. A commit takes the leftmost lane
//! waiting for it; the other lanes waiting for it end in a curve into it (a branch point). Its
//! first parent continues in its lane, and every other parent joins the lane already waiting for
//! it or opens a new one (a merge). Lanes never shift sideways, so a line is one straight run
//! from row to row, and every lane keeps its colour from where it opens to where it ends.
//!
//! Colours go by branch, not by column: every commit belongs to the first branch whose
//! first-parent line reaches it (`main` first), or to the branch named by the merge that brought
//! it in, and a lane takes the colour of the commit that opened it. A branch has one colour
//! wherever it is seen, so a commit, a pull, a fetch or a push never recolours the history.

use std::collections::HashMap;

use super::commit::{Commit, object_hash};

/// One end of a segment: a column, and the colour of the lane it belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lane {
    pub col: u8,
    pub color: u8,
}

/// What one row draws.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct GraphRow {
    /// Where the commit's dot sits, and in which colour.
    pub node: Option<Lane>,
    /// Lanes that pass the row by, top to bottom.
    pub through: Vec<Lane>,
    /// Lanes that come down from the row above into the dot.
    pub into: Vec<Lane>,
    /// Lanes that leave the dot for the row below: the parents.
    pub out: Vec<Lane>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Graph {
    pub rows: Vec<GraphRow>,
    /// How many columns the widest row needs.
    pub columns: u8,
}

/// How many colours the lanes cycle through.
pub const COLORS: u8 = 6;

/// The colour a branch's commits are drawn in: `main` the first, every other branch one of the
/// rest by its name, whichever remote it is seen through.
fn color_for(name: &str) -> u8 {
    let name = ["origin/", "upstream/"]
        .iter()
        .find_map(|remote| name.strip_prefix(remote))
        .unwrap_or(name);
    if name == "main" {
        return 0;
    }
    let hash = object_hash(&[name]);
    1 + (u8::from_str_radix(&hash[..2], 16).unwrap_or(0) % (COLORS - 1))
}

/// The branch a merge's subject names: `Merge branch 'name' …` or `Merge pull request #n from
/// owner/name`.
fn merged_branch(subject: &str) -> Option<&str> {
    if let Some(rest) = subject.strip_prefix("Merge branch '") {
        return rest.split('\'').next();
    }
    let (_, from) = subject
        .strip_prefix("Merge pull request #")?
        .split_once(" from ")?;
    from.split_once('/').map(|(_, branch)| branch)
}

/// Which colour every commit is drawn in. `refs` are walked in order, each claiming the commits
/// on its first-parent line that no earlier ref claimed; what is left was merged in, and takes
/// the colour of the branch its merge names.
pub fn colors(commits: &[Commit], refs: &[(String, String)]) -> HashMap<String, u8> {
    let by_hash: HashMap<&str, &Commit> = commits.iter().map(|c| (c.hash.as_str(), c)).collect();
    let mut owner: HashMap<String, u8> = HashMap::new();
    let claim = |from: &str, color: u8, owner: &mut HashMap<String, u8>| {
        let mut at = Some(from.to_owned());
        while let Some(hash) = at.take() {
            if owner.contains_key(&hash) {
                break;
            }
            at = by_hash
                .get(hash.as_str())
                .and_then(|c| c.parents.first().cloned());
            owner.insert(hash, color);
        }
    };
    for (name, tip) in refs {
        claim(tip, color_for(name), &mut owner);
    }
    for commit in commits.iter().filter(|c| c.is_merge()) {
        let color = color_for(merged_branch(&commit.subject).unwrap_or(&commit.hash));
        for parent in &commit.parents[1..] {
            claim(parent, color, &mut owner);
        }
    }
    owner
}

/// Lays the lanes out. `refs` are `(name, tip)`, in the order their branches claim commits.
pub fn layout(commits: &[Commit], refs: &[(String, String)]) -> Graph {
    let owner = colors(commits, refs);
    let color_of = |hash: &str| owner.get(hash).copied().unwrap_or(0);
    // Each lane: the commit it waits for, and its colour.
    let mut lanes: Vec<Option<(&str, u8)>> = Vec::new();
    let mut graph = Graph::default();

    for commit in commits {
        let waiting: Vec<usize> = (0..lanes.len())
            .filter(|i| lanes[*i].is_some_and(|(hash, _)| hash == commit.hash))
            .collect();
        let at = |i: usize, lanes: &[Option<(&str, u8)>]| Lane {
            col: i as u8,
            color: lanes[i].map_or(0, |(_, color)| color),
        };
        let through = (0..lanes.len())
            .filter(|i| lanes[*i].is_some() && !waiting.contains(i))
            .map(|i| at(i, &lanes))
            .collect();
        let into: Vec<Lane> = waiting.iter().map(|i| at(*i, &lanes)).collect();
        let col = waiting.first().copied().unwrap_or_else(|| free(&mut lanes));
        let color = color_of(&commit.hash);
        for i in &waiting {
            lanes[*i] = None;
        }

        // The line to the first parent is this commit's branch until it reaches the parent; a
        // line to another parent is the branch that was merged.
        let mut out = Vec::new();
        for (n, parent) in commit.parents.iter().enumerate() {
            let parent = parent.as_str();
            if n == 0 {
                lanes[col] = Some((parent, color));
                out.push(Lane {
                    col: col as u8,
                    color,
                });
            } else if let Some(i) = lanes
                .iter()
                .position(|l| l.is_some_and(|(h, _)| h == parent))
            {
                out.push(Lane {
                    col: i as u8,
                    color: color_of(parent),
                });
            } else {
                let i = free(&mut lanes);
                lanes[i] = Some((parent, color_of(parent)));
                out.push(at(i, &lanes));
            }
        }
        while lanes.last().is_some_and(Option::is_none) {
            lanes.pop();
        }
        graph.columns = graph.columns.max(lanes.len() as u8).max(col as u8 + 1);
        graph.rows.push(GraphRow {
            node: Some(Lane {
                col: col as u8,
                color,
            }),
            through,
            into,
            out,
        });
    }
    graph
}

/// The leftmost free lane, opening one at the right when none is.
fn free(lanes: &mut Vec<Option<(&str, u8)>>) -> usize {
    match lanes.iter().position(Option::is_none) {
        Some(i) => i,
        None => {
            lanes.push(None);
            lanes.len() - 1
        }
    }
}
