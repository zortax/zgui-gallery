use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::use_roving_item;

use super::repo::Repo;
use super::status_letter::StatusLetterProps;

/// One file of a commit: its status letter, its name and folder, and its line counts.
#[component]
pub fn ChangedFile(repo: Repo, hash: String, index: usize) -> impl IntoView {
    let Some(file) = repo.find(&hash).and_then(|c| c.files.get(index).cloned()) else {
        return AnyView::new(());
    };
    let node = NodeRef::new();
    let item = use_roving_item(node);
    let selected = move || repo.selected_file.get() == index;
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let spoken = format!(
        "{}, {} lines added, {} removed",
        file.path,
        file.added(),
        file.removed()
    );

    AnyView::new(view! {
        control(
            node_ref = node,
            class = "gitc-file",
            tabindex = move || item.map_or(Focus::Sequential, |item| item.tabindex().get()),
            attr:data-selected = move || on(selected()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = spoken,
            a11y:selected = selected,
            on:focus_in = move |_| {
                if let Some(item) = item {
                    item.activate();
                }
                repo.selected_file.set(index);
            },
            on:click = move |_| repo.selected_file.set(index)
        ) {
            StatusLetter(status = file.status)
            text(class = "gitc-file__name") {{file.name().to_owned()}}
            text(class = "gitc-file__dir") {{file.dir().to_owned()}}
            text(class = "gitc-file__added") {{format!("+{}", file.added())}}
            text(class = "gitc-file__removed") {{format!("−{}", file.removed())}}
        }
    })
}
