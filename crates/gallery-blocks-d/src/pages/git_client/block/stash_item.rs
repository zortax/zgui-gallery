use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::use_roving_item;

use super::repo::Repo;

/// One stash: its name and message, and a button that applies it and drops it.
///
/// The button is always laid out and only shows on hover or focus, so the message never
/// changes width.
#[component]
pub fn StashItem(repo: Repo, index: usize) -> impl IntoView {
    let node = NodeRef::new();
    let item = use_roving_item(node);
    let message = move || {
        repo.stashes
            .with(|s| s.get(index).map(|s| s.message.clone()))
            .unwrap_or_default()
    };
    let files = move || {
        repo.stashes
            .with(|s| s.get(index).map_or(0, |s| s.changes.len()))
    };
    let tip = move || {
        let n = files();
        format!("{}, {n} file{}", message(), if n == 1 { "" } else { "s" })
    };

    view! {
        row(class = "gitc-stash") {
            control(
                node_ref = node,
                class = "gitc-side gitc-stash__entry",
                tabindex = move || item.map_or(Focus::Sequential, |item| item.tabindex().get()),
                a11y:role = {Role::ListBoxOption},
                a11y:label = move || format!("stash@{{{index}}}: {}", tip()),
                on:focus_in = move |_| {
                    if let Some(item) = item {
                        item.activate()
                    }
                },
                on:double_click = move |_| repo.pop_stash(index)
            ) {
                box(class = "gitc-side__icon") { Lucide(icon = lucide::ARCHIVE) }
                column(class = "gitc-stash__text") {
                    text(class = "gitc-stash__name") {{format!("stash@{{{index}}}")}}
                    text(class = "gitc-stash__message") {{move || message()}}
                }
            }
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconXs,
                        class = "gitc-stash__pop",
                        disabled = Signal::derive_local(move || repo.busy()),
                        a11y:label = format!("Apply stash@{{{index}}} and drop it"),
                        on:click = move |_| repo.pop_stash(index)
                    ) {
                        Lucide(icon = lucide::ARCHIVE_RESTORE, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Pop: apply and drop"}
            }
        }
    }
}
