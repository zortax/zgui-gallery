use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::author_avatar::AuthorAvatarProps;
use super::commit::Commit;
use super::graph_cell::GraphCellProps;
use super::history::RefLabel;
use super::ref_pill::RefPillProps;
use super::repo::Repo;
use super::time;

/// The history row at `index`, which shows whichever commit is at that position now.
///
/// A memo narrows the position to the hash of the commit there. A memo wakes its readers only
/// when its own answer changes, so a ref moving or a file being staged rebuilds
/// nothing; a commit added at the top moves every commit down a row and rebuilds the cells of
/// the rows on screen, while the graph column redraws in place.
///
/// A row is not focusable; the list holds the focus, and the row showing the selected commit
/// tells the list that it is the one to name.
#[component]
pub fn CommitRow(repo: Repo, index: usize) -> impl IntoView {
    let hash = Memo::new(move |_| repo.commits.with(|c| c.get(index).map(|c| c.hash.clone())));
    let selected = move || hash.with(|hash| hash.is_some() && repo.selected.with(|s| s == hash));
    let head = move || hash.get().is_some_and(|hash| repo.head_tip() == Some(hash));
    let merge = move || {
        hash.with(|_| repo.commit_at(index))
            .is_some_and(|c| c.is_merge())
    };
    let spoken = move || {
        repo.commit_at(index).map_or(String::new(), |c| {
            format!(
                "{}, {}, {}, {}",
                c.subject,
                c.author().name,
                time::short(c.time),
                c.short()
            )
        })
    };
    let node = NodeRef::new();
    let named = RenderEffect::new(move |_| repo.mark_row(node, selected()));
    on_cleanup_local(move || {
        drop(named);
        repo.mark_row(node, false);
    });
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        row(
            node_ref = node,
            class = "gitc-commit",
            attr:data-selected = move || on(selected()),
            attr:data-head = move || on(head()),
            attr:data-merge = move || on(merge()),
            a11y:role = {Role::Row},
            a11y:label = spoken,
            a11y:selected = selected,
            on:pointer_down = move |ev| {
                if let (true, Some(hash)) = (ev.primary, hash.get_untracked()) {
                    repo.select(&hash);
                }
            }
        ) {
            GraphCell(repo = repo, index = index)
            row(class = "gitc-commit__cells") {{
                move || hash.get().and_then(|_| repo.commit_at(index)).map(|commit| {
                    view! { CommitCells(repo = repo, index = index, commit = commit) }.into_view()
                })
            }}
        }
    }
}

/// A commit's refs and subject, its author, its date and its hash.
#[component]
fn CommitCells(repo: Repo, index: usize, commit: Commit) -> impl IntoView {
    let hash = commit.hash.clone();
    let refs = move || repo.refs_at(&hash);
    let color = repo.graph.with_untracked(|g| {
        g.rows
            .get(index)
            .and_then(|r| r.node)
            .map_or(0, |n| n.color)
    });
    let author = commit.author();

    view! {
        row(class = "gitc-col gitc-col--subject gitc-commit__subject") {
            for label in move || refs(), key = |label: &RefLabel| label.clone() {
                RefPill(label = label, color = color)
            }
            text(class = "gitc-commit__text") {{commit.subject.clone()}}
        }
        row(class = "gitc-col gitc-col--author gitc-commit__author") {
            AuthorAvatar(author = commit.author)
            text(class = "gitc-commit__name") {{author.name}}
        }
        text(class = "gitc-col gitc-col--date gitc-commit__date") {{time::short(commit.time)}}
        text(class = "gitc-col gitc-col--hash gitc-commit__hash") {{commit.short().to_owned()}}
    }
}
