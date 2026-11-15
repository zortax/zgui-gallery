use std::collections::HashMap;
use std::sync::Arc;

use zgui::prelude::*;
use zgui::view::time::IntervalHandle;
use zgui_editor::Document;
use zgui_ui::prelude::*;

use super::commit::{Commit, from_seeds};
use super::data::{BRANCHES, HEAD, NOW, REMOTE_BRANCHES, STASHES, TAGS};
use super::diff::FileDiff;
use super::graph::{Graph, layout};
use super::log_0_3::UP_TO_0_3;
use super::log_0_4::SINCE_0_3;
use super::time;
use super::worktree::{Pending, STASHED, WORKTREE};

/// The height of one history row, in CSS pixels. `VirtualList` is told this rather than measuring.
pub const ROW: f32 = 26.0;

/// The two places the main pane can show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Changes,
    History,
}

/// A local branch.
#[derive(Clone, PartialEq, Debug)]
pub struct Branch {
    pub name: String,
    pub tip: String,
    /// The remote-tracking branch it pulls from and pushes to, such as `origin/main`.
    pub upstream: Option<String>,
    /// Made in this session, so its sidebar entry grows in rather than appearing.
    pub fresh: bool,
}

/// One file with uncommitted changes, and which of its hunks are staged.
#[derive(Clone, PartialEq, Debug)]
pub struct Change {
    pub file: Arc<FileDiff>,
    pub staged: Vec<bool>,
    /// Which list's row is keyed by the bare path. A row keeps its key when its file moves to the
    /// other list, which is what lets the row slide there instead of being rebuilt.
    pub primary_staged: bool,
}

impl Change {
    pub fn from_pending(pending: &Pending) -> Self {
        Self {
            file: Arc::new(FileDiff::parse(pending.path, pending.from, pending.diff)),
            staged: pending.staged.to_vec(),
            primary_staged: pending.staged.iter().all(|s| *s),
        }
    }

    pub fn has(&self, staged: bool) -> bool {
        self.staged.contains(&staged)
    }
}

/// A row of the staging lists: a file, in one of the two lists.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Entry {
    pub path: String,
    pub staged: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Stash {
    pub message: String,
    pub changes: Vec<Change>,
}

/// A long-running operation the status bar reports on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Fetch,
    Pull,
    Push,
    Stash,
    Branch,
    Checkout,
}

/// How the last operation went, for the status bar's message slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Quiet,
    Done,
    Failed,
}

/// The repository and everything about how it is being looked at. Every field is a signal, a
/// stored value or a node handle, so `Repo` is `Copy` and every pane gets the same one. Its
/// methods (in `history.rs`, `refs.rs`, `staging.rs`, `committing.rs`, `remote.rs` and `ops.rs`)
/// are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Repo {
    /// Every commit, newest first, and the lanes they are drawn in, worked out from the commits
    /// and the refs whenever either changes.
    pub commits: RwSignal<Vec<Commit>, LocalStorage>,
    pub graph: Memo<Graph>,

    pub branches: RwSignal<Vec<Branch>, LocalStorage>,
    /// Remote-tracking branches, `origin/main` to the commit it points at.
    pub remote_refs: RwSignal<Vec<(String, String)>, LocalStorage>,
    pub tags: RwSignal<Vec<(String, String)>, LocalStorage>,
    /// The checked-out branch.
    pub head: RwSignal<String, LocalStorage>,
    pub stashes: RwSignal<Vec<Stash>, LocalStorage>,

    pub view: RwSignal<View, LocalStorage>,
    pub selected: RwSignal<Option<String>, LocalStorage>,
    pub selected_file: RwSignal<usize, LocalStorage>,
    /// The history row showing the selected commit, while it is mounted.
    pub current_row: RwSignal<Option<NodeRef>, LocalStorage>,

    pub changes: RwSignal<Vec<Change>, LocalStorage>,
    pub picked: RwSignal<Option<Entry>, LocalStorage>,
    pub picked_row: RwSignal<Option<NodeRef>, LocalStorage>,

    /// Whether diffs show the two sides next to each other.
    pub split: RwSignal<bool, LocalStorage>,

    /// The commit message, mirrored from the composer's document on every edit.
    pub message: RwSignal<String, LocalStorage>,
    pub draft: StoredValue<Document, LocalStorage>,
    pub amend: RwSignal<bool, LocalStorage>,

    pub op: RwSignal<Option<Op>, LocalStorage>,
    /// How far the running operation is, from 0 to 1.
    pub progress: RwSignal<f32, LocalStorage>,
    /// What the status bar says: the running operation's phase, or how the last one went.
    pub phase: RwSignal<String, LocalStorage>,
    pub tone: RwSignal<Tone, LocalStorage>,
    pub(super) ticker: StoredValue<Option<IntervalHandle>, LocalStorage>,
    /// The window's clock, taken where the repository is made: operations start from listeners,
    /// which run outside the component body the clock is looked up in.
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    /// Whether origin's newest commit has been fetched yet.
    pub(super) fetched: RwSignal<bool, LocalStorage>,
    pub(super) toasts: StoredValue<Option<ToastQueue>, LocalStorage>,
    /// The client's clock, in minutes since 1970: new commits are written a few minutes apart.
    pub(super) clock: StoredValue<i64, LocalStorage>,

    /// The history's scroll container, and the element that holds its keyboard.
    pub port: NodeRef,
    pub list: NodeRef,
    /// The staging lists' scroll container, and the element that holds their keyboard.
    pub files_port: NodeRef,
    pub files: NodeRef,
    pub composer: NodeRef,
}

/// The refs in the order their branches claim commits for the graph's colours: `main`, the
/// other local branches, then what only a remote has.
fn branch_order(
    branches: RwSignal<Vec<Branch>, LocalStorage>,
    remotes: RwSignal<Vec<(String, String)>, LocalStorage>,
) -> Vec<(String, String)> {
    let mut order: Vec<(String, String)> =
        branches.with(|b| b.iter().map(|b| (b.name.clone(), b.tip.clone())).collect());
    order.sort_by_key(|(name, _)| name != "main");
    order.extend(remotes.get());
    order
}

impl Repo {
    pub fn new() -> Self {
        let mut known = HashMap::new();
        let commits = from_seeds(SINCE_0_3.iter().chain(UP_TO_0_3), &mut known);
        let hash = |key: &str| known[key].clone();
        let branches = BRANCHES
            .iter()
            .map(|(name, tip, upstream)| Branch {
                name: (*name).to_owned(),
                tip: hash(tip),
                upstream: upstream.map(str::to_owned),
                fresh: false,
            })
            .collect();
        let refs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
            list.iter()
                .map(|(name, tip)| ((*name).to_owned(), hash(tip)))
                .collect()
        };
        let stashes = STASHES
            .iter()
            .map(|(message, contents)| Stash {
                message: message
                    .split(' ')
                    .map(|word| known.get(word).map_or(word, |hash| &hash[..7]))
                    .collect::<Vec<_>>()
                    .join(" "),
                changes: contents
                    .iter()
                    .map(|i| Change::from_pending(&STASHED[*i]))
                    .collect(),
            })
            .collect();
        let selected = commits.first().map(|c| c.hash.clone());
        let commits = RwSignal::new_local(commits);
        let branches = RwSignal::new_local(branches);
        let remote_refs = RwSignal::new_local(refs(REMOTE_BRANCHES));

        Self {
            graph: Memo::new(move |_| {
                commits.with(|commits| layout(commits, &branch_order(branches, remote_refs)))
            }),
            commits,
            branches,
            remote_refs,
            tags: RwSignal::new_local(refs(TAGS)),
            head: RwSignal::new_local(HEAD.to_owned()),
            stashes: RwSignal::new_local(stashes),
            view: RwSignal::new_local(View::Changes),
            selected: RwSignal::new_local(selected),
            selected_file: RwSignal::new_local(0),
            current_row: RwSignal::new_local(None),
            changes: RwSignal::new_local(WORKTREE.iter().map(Change::from_pending).collect()),
            picked: RwSignal::new_local(Some(Entry {
                path: "src/filter/bloom.rs".to_owned(),
                staged: false,
            })),
            picked_row: RwSignal::new_local(None),
            split: RwSignal::new_local(false),
            message: RwSignal::new_local(String::new()),
            draft: StoredValue::new_local(Document::new("")),
            amend: RwSignal::new_local(false),
            op: RwSignal::new_local(None),
            progress: RwSignal::new_local(0.0),
            phase: RwSignal::new_local(String::new()),
            tone: RwSignal::new_local(Tone::Quiet),
            ticker: StoredValue::new_local(None),
            timers: StoredValue::new_local(Timers::current()),
            fetched: RwSignal::new_local(false),
            toasts: StoredValue::new_local(use_toaster()),
            clock: StoredValue::new_local(time::parse(NOW)),
            port: NodeRef::new(),
            list: NodeRef::new(),
            files_port: NodeRef::new(),
            files: NodeRef::new(),
            composer: NodeRef::new(),
        }
    }

    /// Says something in a toast, when the page has a toaster.
    pub(super) fn toast(self, toast: Toast) {
        if let Some(toasts) = self.toasts.get_value() {
            toasts.push(toast);
        }
    }

    /// Whether an operation is running, tracked.
    pub fn busy(self) -> bool {
        self.op.get().is_some()
    }
}
