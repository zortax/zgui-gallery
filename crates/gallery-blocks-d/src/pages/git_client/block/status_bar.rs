use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::repo::{Repo, Tone};

/// The line under the window: the branch, how far it is from its upstream, what is running or
/// how the last operation went, and the working copy.
///
/// A two-pixel track along the top edge is always there; while an operation runs it fills, and
/// it fades out when the operation is done. Every count has a slot sized for its widest value
/// in tabular figures, and the message ellipsizes in a slot of its own.
#[component]
pub fn StatusBar(repo: Repo) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let counts = move || repo.head_ahead_behind();
    let ahead = move || counts().map_or("–".to_owned(), |(a, _)| a.to_string());
    let behind = move || counts().map_or("–".to_owned(), |(_, b)| b.to_string());
    let tone = move || match (repo.busy(), repo.tone.get()) {
        (true, _) => "busy",
        (false, Tone::Quiet) => "quiet",
        (false, Tone::Done) => "done",
        (false, Tone::Failed) => "failed",
    };
    let message = move || {
        let phase = repo.phase.get();
        if phase.is_empty() {
            "Ready".to_owned()
        } else {
            phase
        }
    };
    let tracking = move || {
        repo.branch(&repo.head.get())
            .and_then(|b| b.upstream)
            .unwrap_or_else(|| "no upstream".to_owned())
    };
    let wc = move || {
        let (unstaged, staged) = (repo.count(false), repo.count(true));
        format!("{unstaged} unstaged · {staged} staged")
    };

    view! {
        row(class = "gitc-status", a11y:role = {Role::Status}) {
            box(class = "gitc-status__track", attr:data-on = move || on(repo.busy())) {
                box(
                    class = "gitc-status__fill",
                    style:transform = move || Some(format!("scale({:.3}, 1)", repo.progress.get()))
                )
            }
            row(class = "gitc-status__branch") {
                Lucide(icon = lucide::GIT_BRANCH, size = IconSize::Sm)
                text(class = "gitc-status__head") {{move || repo.head.get()}}
            }
            row(class = "gitc-status__sync", a11y:label = move || format!("{} ahead, {} behind {}", ahead(), behind(), tracking())) {
                Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm)
                text(class = "gitc-status__count") {{move || ahead()}}
                Lucide(icon = lucide::ARROW_DOWN, size = IconSize::Sm)
                text(class = "gitc-status__count") {{move || behind()}}
            }
            text(class = "gitc-status__upstream") {{move || tracking()}}
            row(class = "gitc-status__op", attr:data-tone = move || Some(tone().to_owned())) {
                box(class = "gitc-status__dot")
                text(class = "gitc-status__message") {{move || message()}}
            }
            text(class = "gitc-status__wc") {{move || wc()}}
        }
    }
}
