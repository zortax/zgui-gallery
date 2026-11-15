use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::author_avatar::AuthorAvatarProps;
use super::committing::{LINE_HARD, SUMMARY_SOFT};
use super::data::{AUTHORS, ME};
use super::message_box::MessageBoxProps;
use super::repo::Repo;

/// The next commit: who writes it, the message, whether it replaces the last one, and the
/// button that makes it.
///
/// The hint line under the message is always there and says what is in the way, or what the
/// commit will hold. The summary counter is a tabular slot sized for `999/50`, and Commit and
/// Amend share one stacked cell.
#[component]
pub fn Composer(repo: Repo) -> impl IntoView {
    let me = &AUTHORS[usize::from(ME)];
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let len = move || repo.summary_len();
    let level = move || match len() {
        n if n > LINE_HARD => "hard",
        n if n > SUMMARY_SOFT => "soft",
        _ => "ok",
    };
    let hint = move || {
        let staged = repo.count(true);
        let amend = repo.amend.get();
        match len() {
            n if n > LINE_HARD => {
                return format!("The summary is {n} characters; most tools cut it at {LINE_HARD}");
            }
            n if n > SUMMARY_SOFT => {
                return format!("Keep the summary under {SUMMARY_SOFT} characters if you can");
            }
            _ => {}
        }
        if amend && repo.amend_rewrites_published() {
            return "This commit is already on origin: amending rewrites published history"
                .to_owned();
        }
        if staged == 0 && !amend {
            return "Stage files or hunks to commit them".to_owned();
        }
        if repo.summary().trim().is_empty() {
            return "Write a summary on the first line, then a blank line and the details"
                .to_owned();
        }
        let files = if staged == 1 {
            "1 file".to_owned()
        } else {
            format!("{staged} files")
        };
        format!("{files} staged · Ctrl+Enter to commit")
    };
    let warn =
        move || len() > SUMMARY_SOFT || (repo.amend.get() && repo.amend_rewrites_published());
    let amend = Binding::controlled(repo.amend, move |on: bool| repo.set_amend(on));

    view! {
        column(class = "gitc-composer") {
            row(class = "gitc-composer__head") {
                AuthorAvatar(author = ME)
                text(class = "gitc-composer__name") {{me.name}}
                text(class = "gitc-composer__email") {{me.email}}
                spacer()
                label(class = "gitc-composer__amend") {
                    Switch(checked = amend, size = SwitchSize::Sm, class = "gitc-amend")
                    text {"Amend last commit"}
                }
            }
            MessageBox(repo = repo)
            row(class = "gitc-composer__foot") {
                text(class = "gitc-composer__hint", attr:data-warn = move || on(warn())) {{move || hint()}}
                text(
                    class = "gitc-composer__count",
                    attr:data-level = move || Some(level().to_owned()),
                    a11y:label = move || format!("Summary: {} of {SUMMARY_SOFT} characters", len())
                ) {{move || format!("{}/{SUMMARY_SOFT}", len())}}
                Button(
                    size = ButtonSize::Sm,
                    class = "gitc-commit-button",
                    disabled = Signal::derive_local(move || !repo.can_commit()),
                    on:click = move |_| repo.commit()
                ) {
                    Lucide(icon = lucide::GIT_COMMIT_HORIZONTAL)
                    stack(class = "gitc-swap") {
                        text(class = "gitc-swap__face", attr:data-on = move || on(!repo.amend.get())) {"Commit"}
                        text(class = "gitc-swap__face", attr:data-on = move || on(repo.amend.get())) {"Amend"}
                    }
                }
            }
        }
    }
}
