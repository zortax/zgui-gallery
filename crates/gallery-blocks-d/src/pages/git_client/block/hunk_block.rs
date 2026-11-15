use std::sync::Arc;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::diff::FileDiff;
use super::diff_view::DiffSource;
use super::repo::Repo;

/// One hunk: its header line, and the lines below it.
///
/// In the working copy the header carries the hunk's own Stage or Unstage button. Both faces
/// are laid out in one stacked cell, and a staged hunk stays where it is with a tinted header,
/// so staging a hunk changes no size anywhere in the diff.
#[component]
pub fn HunkBlock(
    repo: Repo,
    file: Arc<FileDiff>,
    index: usize,
    source: DiffSource,
    children: Children,
) -> impl IntoView {
    let hunk = &file.hunks[index];
    let path = file.path.clone();
    let staged = {
        let path = path.clone();
        move || {
            source == DiffSource::Working
                && repo.changes.with(|c| {
                    c.iter()
                        .find(|c| c.file.path == path)
                        .is_some_and(|c| c.staged.get(index) == Some(&true))
                })
        }
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let action = (source == DiffSource::Working).then(|| {
        let staged = staged.clone();
        let label = {
            let staged = staged.clone();
            let header = hunk.header();
            move || format!("{} hunk {header}", if staged() { "Unstage" } else { "Stage" })
        };
        view! {
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Xs,
                class = "gitc-hunk__action",
                disabled = Signal::derive_local(move || repo.busy()),
                a11y:label = label,
                on:click = move |_| repo.toggle_hunk(&path, index)
            ) {
                stack(class = "gitc-swap") {
                    row(class = "gitc-swap__face", attr:data-on = {let s = staged.clone(); move || on(!s())}) {
                        Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                        text {"Stage hunk"}
                    }
                    row(class = "gitc-swap__face", attr:data-on = {let s = staged.clone(); move || on(s())}) {
                        Lucide(icon = lucide::MINUS, size = IconSize::Sm)
                        text {"Unstage hunk"}
                    }
                }
            }
        }
        .into_view()
    });

    view! {
        column(class = "gitc-hunk", attr:data-staged = {let s = staged.clone(); move || on(s())}) {
            row(class = "gitc-hunk__head") {
                text(class = "gitc-hunk__range") {{hunk.header()}}
                text(class = "gitc-hunk__section") {{hunk.section.clone()}}
                text(class = "gitc-hunk__state", attr:data-on = move || on(staged())) {"Staged"}
                {action}
            }
            {children.into_view_once()}
        }
    }
}
