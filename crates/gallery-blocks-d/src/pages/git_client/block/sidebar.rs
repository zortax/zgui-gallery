use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::{Orientation, RovingFocusProps};

use super::data::REMOTES;
use super::repo::{Repo, View};
use super::side_group::SideGroupProps;
use super::side_item::{SideItemProps, Target};
use super::stash_item::StashItemProps;

/// Where the branch stands against its upstream, as `↑2 ↓1`.
pub fn arrows(counts: Option<(usize, usize)>) -> String {
    let Some((ahead, behind)) = counts else {
        return String::new();
    };
    let mut out = Vec::new();
    if ahead > 0 {
        out.push(format!("↑{ahead}"));
    }
    if behind > 0 {
        out.push(format!("↓{behind}"));
    }
    out.join(" ")
}

/// The repository's places: the working copy and the history, then every branch, remote, tag
/// and stash.
///
/// The column scrolls on its own and keeps its scrollbar gutter at all times, so a section
/// opening past the bottom never narrows the names.
#[component]
pub fn Sidebar(repo: Repo) -> impl IntoView {
    let changes = Signal::derive_local(move || repo.changes.with(|c| c.len().to_string()));
    let commits = Signal::derive_local(move || repo.commits.with(|c| c.len().to_string()));
    let n = |f: fn(Repo) -> usize| Signal::derive_local(move || f(repo).to_string());
    let remotes = REMOTES
        .iter()
        .map(|(remote, url)| {
            view! { RemoteGroup(repo = repo, remote = remote, url = url) }.into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "gitc-sidebar") {
            column(class = "gitc-sidebar__scroll") {
                text(class = "gitc-sidebar__heading") {"Workspace"}
                RovingFocus(orientation = Orientation::Vertical, wrap = false, class = "gitc-group__items", a11y:role = {Role::ListBox}, a11y:label = "Workspace") {
                    SideItem(repo = repo, target = Target::View(View::Changes), icon = lucide::FILE_DIFF, label = "Changes", meta = changes)
                    SideItem(repo = repo, target = Target::View(View::History), icon = lucide::HISTORY, label = "History", meta = commits)
                }
                SideGroup(title = "Branches", count = n(|r| r.branches.with(Vec::len))) {
                    for name in move || repo.branches.with(|b| b.iter().map(|b| b.name.clone()).collect::<Vec<_>>()), key = |name: &String| name.clone() {
                        BranchItem(repo = repo, name = name)
                    }
                }
                SideGroup(title = "Remotes", count = Signal::stored_local(REMOTES.len().to_string())) {
                    {remotes}
                }
                SideGroup(title = "Tags", count = n(|r| r.tags.with(Vec::len)), open = false) {
                    for name in move || repo.tags.with(|t| t.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>()), key = |name: &String| name.clone() {
                        SideItem(repo = repo, target = Target::Tag(name.clone()), icon = lucide::TAG, label = name)
                    }
                }
                SideGroup(title = "Stashes", count = n(|r| r.stashes.with(Vec::len))) {
                    for index in move || (0..repo.stashes.with(Vec::len)).collect::<Vec<_>>(), key = |i: &usize| *i {
                        StashItem(repo = repo, index = index)
                    }
                }
            }
        }
    }
}

/// A local branch, with where it stands against its upstream.
#[component]
fn BranchItem(repo: Repo, name: String) -> impl IntoView {
    let meta = {
        let name = name.clone();
        Signal::derive_local(move || arrows(repo.ahead_behind(&name)))
    };
    let fresh = repo.branch(&name).is_some_and(|b| b.fresh);
    view! {
        SideItem(repo = repo, target = Target::Branch(name.clone()), icon = lucide::GIT_BRANCH, label = name, meta = meta, fresh = fresh)
    }
}

/// One remote and its branches, folded under its name.
#[component]
fn RemoteGroup(repo: Repo, remote: &'static str, url: &'static str) -> impl IntoView {
    let prefix = format!("{remote}/");
    let names = move || {
        repo.remote_refs.with(|refs| {
            refs.iter()
                .filter(|(name, _)| name.starts_with(&prefix))
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>()
        })
    };
    let count = Signal::derive_local({
        let names = names.clone();
        move || names().len().to_string()
    });
    view! {
        SideGroup(title = remote, count = count, open = remote == "origin", nested = true, icon = lucide::CLOUD) {
            text(class = "gitc-side__url") {{url}}
            for name in move || names(), key = |name: &String| name.clone() {
                SideItem(
                    repo = repo,
                    target = Target::Remote(name.clone()),
                    icon = lucide::GIT_BRANCH,
                    label = name.split_once('/').map_or(name.as_str(), |(_, b)| b).to_owned(),
                    nested = true
                )
            }
        }
    }
}
