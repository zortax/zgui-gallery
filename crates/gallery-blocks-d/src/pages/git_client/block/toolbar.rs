use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::branch_switcher::BranchSwitcherProps;
use super::data::{REPO_NAME, REPO_PATH};
use super::new_branch::NewBranchProps;
use super::remote_button::RemoteButtonProps;
use super::repo::{Op, Repo};

/// The repository, the branch switcher, and the operations that talk to a remote or put work
/// away.
///
/// Every button is always there. One that cannot act right now is disabled, so the bar never
/// reflows while an operation runs.
#[component]
pub fn Toolbar(repo: Repo) -> impl IntoView {
    let ahead = Signal::derive_local(move || repo.head_ahead_behind().map_or(0, |(a, _)| a));
    let behind = Signal::derive_local(move || repo.head_ahead_behind().map_or(0, |(_, b)| b));
    let tracks = move || {
        repo.branch(&repo.head.get())
            .is_some_and(|b| b.upstream.is_some())
    };
    let pull_off = Signal::derive_local(move || repo.busy() || !tracks());
    let push_off = Signal::derive_local(move || repo.busy() || (tracks() && ahead.get() == 0));
    let stash_off = Signal::derive_local(move || repo.busy() || repo.changes.with(Vec::is_empty));

    view! {
        row(class = "gitc-toolbar", a11y:role = {Role::Toolbar}, a11y:label = "Repository") {
            row(class = "gitc-repo") {
                box(class = "gitc-repo__icon") { Lucide(icon = lucide::FOLDER_GIT_2) }
                column(class = "gitc-repo__text") {
                    text(class = "gitc-repo__name") {{REPO_NAME}}
                    text(class = "gitc-repo__path") {{REPO_PATH}}
                }
            }
            BranchSwitcher(repo = repo)
            Separator(orientation = SeparatorOrientation::Vertical, class = "gitc-toolbar__rule")
            row(class = "gitc-toolbar__group") {
                RemoteButton(
                    repo = repo,
                    op = Op::Fetch,
                    icon = lucide::REFRESH_CW,
                    label = "Fetch",
                    hint = "Fetch from origin",
                    disabled = Signal::derive_local(move || repo.busy())
                )
                RemoteButton(
                    repo = repo,
                    op = Op::Pull,
                    icon = lucide::ARROW_DOWN_TO_LINE,
                    label = "Pull",
                    hint = "Pull from the upstream branch",
                    count = behind,
                    disabled = pull_off
                )
                RemoteButton(
                    repo = repo,
                    op = Op::Push,
                    icon = lucide::ARROW_UP_FROM_LINE,
                    label = "Push",
                    hint = "Push to origin",
                    count = ahead,
                    disabled = push_off
                )
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "gitc-toolbar__rule")
            row(class = "gitc-toolbar__group") {
                RemoteButton(
                    repo = repo,
                    op = Op::Stash,
                    icon = lucide::ARCHIVE,
                    label = "Stash",
                    hint = "Stash every uncommitted change",
                    disabled = stash_off
                )
                NewBranch(repo = repo)
            }
        }
    }
}
