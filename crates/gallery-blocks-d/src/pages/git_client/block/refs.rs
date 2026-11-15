use std::collections::HashSet;

use zgui::prelude::*;

use super::repo::{Branch, Op, Repo};

/// Branches, and where they stand against their upstreams.
impl Repo {
    pub fn branch(self, name: &str) -> Option<Branch> {
        self.branches
            .with(|b| b.iter().find(|branch| branch.name == name).cloned())
    }

    /// The commit the checked-out branch points at, tracked.
    pub fn head_tip(self) -> Option<String> {
        self.branch(&self.head.get()).map(|b| b.tip)
    }

    pub fn remote_tip(self, name: &str) -> Option<String> {
        self.remote_refs.with(|refs| {
            refs.iter()
                .find(|(remote, _)| remote == name)
                .map(|(_, tip)| tip.clone())
        })
    }

    /// Every commit reachable from `tip`, tracked.
    fn reachable(self, tip: &str) -> HashSet<String> {
        self.commits.with(|commits| {
            let mut seen = HashSet::new();
            let mut stack = vec![tip.to_owned()];
            while let Some(hash) = stack.pop() {
                if !seen.insert(hash.clone()) {
                    continue;
                }
                if let Some(commit) = commits.iter().find(|c| c.hash == hash) {
                    stack.extend(commit.parents.iter().cloned());
                }
            }
            seen
        })
    }

    /// How many commits the branch has that its upstream does not, and the other way round.
    /// `None` for a branch that tracks nothing, tracked.
    pub fn ahead_behind(self, name: &str) -> Option<(usize, usize)> {
        let branch = self.branch(name)?;
        let upstream = self.remote_tip(branch.upstream.as_deref()?)?;
        let ours = self.reachable(&branch.tip);
        let theirs = self.reachable(&upstream);
        Some((
            ours.difference(&theirs).count(),
            theirs.difference(&ours).count(),
        ))
    }

    /// Where the checked-out branch stands, tracked.
    pub fn head_ahead_behind(self) -> Option<(usize, usize)> {
        self.ahead_behind(&self.head.get())
    }

    /// Moves `name` to `tip`.
    pub(super) fn move_branch(self, name: &str, tip: &str) {
        self.branches.update(|branches| {
            if let Some(branch) = branches.iter_mut().find(|b| b.name == name) {
                branch.tip = tip.to_owned();
            }
        });
    }

    /// Why `name` cannot be a new branch, if it cannot.
    pub fn branch_name_problem(self, name: &str) -> Option<&'static str> {
        let name = name.trim();
        if name.is_empty() {
            return Some("Name the branch");
        }
        let bad = name.contains(['~', '^', ':', '?', '*', '[', '\\', ' '])
            || name.contains("..")
            || name.contains("@{")
            || name.starts_with(['-', '/'])
            || name.ends_with(['/', '.'])
            || name.ends_with(".lock");
        if bad {
            return Some("Not a valid branch name");
        }
        if self
            .branches
            .with(|b| b.iter().any(|branch| branch.name == name))
        {
            return Some("A branch with this name already exists");
        }
        None
    }

    /// Checks `name` out, carrying the working copy along, as git does when nothing conflicts.
    pub fn checkout(self, name: String) {
        if self.head.get_untracked() == name || self.busy_now() {
            return;
        }
        let label = format!("Switching to {name}");
        self.run(
            Op::Checkout,
            420,
            move |_| label.clone(),
            move |repo| {
                repo.head.set(name.clone());
                if let Some(tip) = repo.branch(&name).map(|b| b.tip) {
                    repo.select(&tip);
                }
                Ok(format!("Switched to branch '{name}'"))
            },
        );
    }

    /// Creates a branch at the checked-out commit, and checks it out if asked.
    pub fn create_branch(self, name: String, switch: bool) {
        let Some(tip) = self.head_tip_untracked() else {
            return;
        };
        if self.branch_name_problem(&name).is_some() || self.busy_now() {
            return;
        }
        let label = format!("Creating {name}");
        self.run(
            Op::Branch,
            360,
            move |_| label.clone(),
            move |repo| {
                repo.branches.update(|branches| {
                    branches.push(Branch {
                        name: name.clone(),
                        tip: tip.clone(),
                        upstream: None,
                        fresh: true,
                    });
                    branches.sort_by(|a, b| a.name.cmp(&b.name));
                });
                if switch {
                    repo.head.set(name.clone());
                }
                let verb = if switch {
                    "Switched to a new branch"
                } else {
                    "Created branch"
                };
                Ok(format!("{verb} '{name}' at {}", &tip[..7]))
            },
        );
    }

    pub(super) fn head_tip_untracked(self) -> Option<String> {
        let head = self.head.get_untracked();
        self.branches.with_untracked(|b| {
            b.iter()
                .find(|branch| branch.name == head)
                .map(|branch| branch.tip.clone())
        })
    }
}
