use std::collections::HashMap;
use std::sync::Arc;

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::commit::{Commit, from_seeds, object_hash};
use super::data::{ME, REMOTES};
use super::log_0_4::FETCHED;
use super::repo::{Op, Repo, Stash};

/// The talk between client and server, phase by phase, for how far along `p` is.
fn transfer(verb: &str, p: f32) -> String {
    let pct = |from: f32, to: f32| (((p - from) / (to - from)).clamp(0.0, 1.0) * 100.0) as u32;
    match p {
        p if p < 0.15 => format!("{verb}: connecting to github.com"),
        p if p < 0.35 => {
            let n = pct(0.15, 0.35);
            format!("{verb}: counting objects {n:>3}% ({:>2}/12)", n * 12 / 100)
        }
        p if p < 0.85 => {
            let n = pct(0.35, 0.85);
            format!(
                "{verb}: receiving objects {n:>3}% ({:>2}/36), {:>3} KiB",
                n * 36 / 100,
                n * 412 / 100
            )
        }
        _ => format!("{verb}: resolving deltas 100% (9/9)"),
    }
}

/// Fetching, pulling, pushing and stashing: talking to a server that is not there, at the pace
/// a real one would answer.
impl Repo {
    /// Downloads what origin has: the first time, one new commit on `origin/main`.
    pub fn fetch(self) {
        self.run(
            Op::Fetch,
            1700,
            |p| transfer("Fetching origin", p),
            |repo| {
                if repo.fetched.get_untracked() {
                    return Ok("Fetched origin: everything is up to date".to_owned());
                }
                repo.fetched.set(true);
                let base = repo.remote_tip("origin/main").unwrap_or_default();
                let mut known = HashMap::from([("c56", base)]);
                let commit = from_seeds([&FETCHED].into_iter(), &mut known).remove(0);
                let short = commit.short().to_owned();
                repo.set_remote("origin/main", &commit.hash);
                repo.prepend(commit);
                Ok(format!(
                    "Fetched origin: origin/main is now at {short}, 1 new commit"
                ))
            },
        );
    }

    /// Fetches, then brings the checked-out branch up to its upstream: a fast-forward when it
    /// has nothing of its own, a merge commit when both sides moved.
    pub fn pull(self) {
        self.run(
            Op::Pull,
            2000,
            |p| transfer("Pulling", p),
            |repo| {
                let head = repo.head.get_untracked();
                let Some(upstream) = repo.branch(&head).and_then(|b| b.upstream) else {
                    return Err(format!("'{head}' has no upstream branch to pull from"));
                };
                let theirs = repo.remote_tip(&upstream).unwrap_or_default();
                let ours = repo.head_tip_untracked().unwrap_or_default();
                match repo.ahead_behind(&head) {
                    Some((_, 0)) | None => Ok(format!("Already up to date with {upstream}")),
                    Some((0, _)) => {
                        repo.move_branch(&head, &theirs);
                        Ok(format!("Fast-forwarded {head} to {}", &theirs[..7]))
                    }
                    Some(_) => {
                        let commit = repo.merge_commit(&head, &upstream, ours, theirs);
                        let short = commit.short().to_owned();
                        repo.move_branch(&head, &commit.hash);
                        repo.prepend(commit);
                        Ok(format!("Merged {upstream} into {head} as {short}"))
                    }
                }
            },
        );
    }

    fn merge_commit(self, head: &str, upstream: &str, ours: String, theirs: String) -> Commit {
        let (remote, branch) = upstream.split_once('/').unwrap_or(("origin", upstream));
        let url = REMOTES
            .iter()
            .find(|(name, _)| *name == remote)
            .map_or("", |(_, url)| url);
        let subject = format!("Merge branch '{branch}' of {url} into {head}");
        let files = self
            .find(&theirs)
            .map_or_else(|| Arc::from([]), |c| c.files);
        let time = self.next_minute();
        Commit {
            hash: object_hash(&[&subject, &ours, &theirs, &time.to_string()]),
            parents: vec![ours, theirs],
            author: ME,
            time,
            subject,
            body: String::new(),
            files,
        }
    }

    /// Sends the checked-out branch to origin. Origin refuses while it has commits the branch
    /// does not, as a real server would.
    pub fn push(self) {
        self.run(Op::Push, 1500, |p| transfer("Pushing to origin", p), |repo| {
            let head = repo.head.get_untracked();
            let tip = repo.head_tip_untracked().unwrap_or_default();
            let upstream = repo
                .branch(&head)
                .and_then(|b| b.upstream)
                .unwrap_or_else(|| format!("origin/{head}"));
            match repo.ahead_behind(&head) {
                Some((_, behind @ 1..)) => {
                    let commits = if behind == 1 { "a commit" } else { "commits" };
                    Err(format!("Push rejected: {upstream} has {commits} that {head} does not. Pull first."))
                }
                Some((ahead, _)) => {
                    repo.set_remote(&upstream, &tip);
                    let s = if ahead == 1 { "" } else { "s" };
                    Ok(format!("Pushed {ahead} commit{s} to {upstream}"))
                }
                None => {
                    repo.set_remote(&upstream, &tip);
                    repo.branches.update(|branches| {
                        if let Some(b) = branches.iter_mut().find(|b| b.name == head) {
                            b.upstream = Some(upstream.clone());
                        }
                    });
                    Ok(format!("Published {head} as {upstream}"))
                }
            }
        });
    }

    /// Puts every uncommitted change away on the stash.
    pub fn stash(self) {
        if self.changes.with_untracked(Vec::is_empty) {
            return;
        }
        self.run(
            Op::Stash,
            450,
            |_| "Saving working directory and index state".to_owned(),
            |repo| {
                let head = repo.head.get_untracked();
                let subject = repo
                    .head_tip_untracked()
                    .and_then(|tip| repo.find(&tip))
                    .map(|c| format!("{} {}", c.short(), c.subject))
                    .unwrap_or_default();
                let changes = repo.changes.get_untracked();
                let count = changes.len();
                repo.stashes.update(|stashes| {
                    stashes.insert(
                        0,
                        Stash {
                            message: format!("WIP on {head}: {subject}"),
                            changes,
                        },
                    );
                });
                repo.changes.set(Vec::new());
                repo.picked.set(None);
                Ok(format!("Stashed {count} changed files as stash@{{0}}"))
            },
        );
    }

    /// Applies the stash at `index` to the working copy and drops it.
    pub fn pop_stash(self, index: usize) {
        self.run(
            Op::Stash,
            380,
            |_| "Applying stash".to_owned(),
            move |repo| {
                let Some(stash) = repo.stashes.with_untracked(|s| s.get(index).cloned()) else {
                    return Err("That stash is gone".to_owned());
                };
                let clash = stash.changes.iter().find(|c| {
                    repo.changes
                        .with_untracked(|own| own.iter().any(|o| o.file.path == c.file.path))
                });
                if let Some(clash) = clash {
                    return Err(format!(
                        "Cannot apply stash@{{{index}}}: {} has local changes",
                        clash.file.path
                    ));
                }
                repo.changes.update(|own| {
                    own.extend(stash.changes.iter().cloned());
                    own.sort_by(|a, b| a.file.path.cmp(&b.file.path));
                });
                repo.stashes.update(|s| {
                    s.remove(index);
                });
                Ok(format!("Applied stash@{{{index}}} and dropped it"))
            },
        );
    }

    /// Points the remote-tracking branch `name` at `tip`, adding it when it is new.
    fn set_remote(self, name: &str, tip: &str) {
        self.remote_refs
            .update(|refs| match refs.iter_mut().find(|(n, _)| n == name) {
                Some(entry) => entry.1 = tip.to_owned(),
                None => {
                    refs.push((name.to_owned(), tip.to_owned()));
                    refs.sort();
                }
            });
    }

    /// Adds a commit at the top of the history.
    pub(super) fn prepend(self, commit: Commit) {
        self.commits.update(|commits| commits.insert(0, commit));
        self.hold_rows(1);
    }
}

impl Repo {
    /// Says `message` in a toast as well as in the status bar.
    pub(super) fn announce(self, message: &str, failed: bool) {
        let kind = if failed {
            ToastKind::Error
        } else {
            ToastKind::Success
        };
        self.toast(Toast::new(message.to_owned()).kind(kind));
    }
}
