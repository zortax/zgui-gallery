use std::sync::Arc;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::diff::FileDiff;
use super::repo::Repo;
use super::status_letter::StatusLetterProps;

/// The file a diff shows, its line counts, and the switch between one column and two.
///
/// The switch writes one setting every diff view shares, so the history and the working copy
/// always show diffs the same way.
#[component]
pub fn DiffHeader(repo: Repo, file: Signal<Option<Arc<FileDiff>>, LocalStorage>) -> impl IntoView {
    let mode = Binding::controlled(
        Signal::derive_local(move || {
            vec![if repo.split.get() { "split" } else { "unified" }.to_owned()]
        }),
        move |values: Vec<String>| {
            if let Some(value) = values.first() {
                repo.split.set(value == "split");
            }
        },
    );
    let path = move || {
        file.get().map_or(String::new(), |f| match &f.from {
            Some(from) => format!("{from} → {}", f.path),
            None => f.path.clone(),
        })
    };
    let added = move || {
        file.get()
            .map_or(String::new(), |f| format!("+{}", f.added()))
    };
    let removed = move || {
        file.get()
            .map_or(String::new(), |f| format!("−{}", f.removed()))
    };
    let hunks = move || {
        file.get().map_or(String::new(), |f| {
            let n = f.hunks.len();
            format!("{n} hunk{}", if n == 1 { "" } else { "s" })
        })
    };
    view! {
        row(class = "gitc-diff-head") {
            box(class = "gitc-diff-head__letter") {{
                move || file.get().map(|f| view! { StatusLetter(status = f.status) }.into_view())
            }}
            text(class = "gitc-diff-head__path") {{move || path()}}
            text(class = "gitc-diff-head__hunks") {{move || hunks()}}
            text(class = "gitc-diff-head__added") {{move || added()}}
            text(class = "gitc-diff-head__removed") {{move || removed()}}
            ToggleGroup(
                value = mode,
                selection = ToggleSelection::Single,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Diff layout",
                class = "gitc-diff-head__mode"
            ) {
                ToggleGroupItem(value = "unified", label = "Unified", class = "gitc-mode__unified") {
                    Lucide(icon = lucide::ROWS_2)
                }
                ToggleGroupItem(value = "split", label = "Split", class = "gitc-mode__split") {
                    Lucide(icon = lucide::COLUMNS_2)
                }
            }
        }
    }
}
