use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::use_roving_item;

use super::repo::{Repo, View};

/// What a sidebar entry stands for.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Target {
    View(View),
    Branch(String),
    Remote(String),
    Tag(String),
}

impl Target {
    /// The commit the entry points at now, tracked. A view points at none.
    fn tip(&self, repo: Repo) -> Option<String> {
        match self {
            Self::View(_) => None,
            Self::Branch(name) => repo.branch(name).map(|b| b.tip),
            Self::Remote(name) => repo.remote_tip(name),
            Self::Tag(name) => repo.tags.with(|t| {
                t.iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, tip)| tip.clone())
            }),
        }
    }
}

/// One entry of the sidebar: an icon, a name and a short note on the right.
///
/// Pressing a view shows it; pressing a ref shows its commit in the history; double-clicking a
/// local branch checks it out. The entry that is showing is a fill, the checked-out branch is a
/// colour, and neither is a bar or a heavier weight.
#[component]
pub fn SideItem(
    repo: Repo,
    target: Target,
    icon: &'static str,
    #[prop(into)] label: String,
    #[prop(into, default = Signal::stored_local(String::new()))] meta: Signal<String, LocalStorage>,
    #[prop(default = false)] nested: bool,
    #[prop(default = false)] fresh: bool,
) -> impl IntoView {
    let node = NodeRef::new();
    let item = use_roving_item(node);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let selected = {
        let target = target.clone();
        move || match &target {
            Target::View(view) => repo.view.get() == *view,
            other => {
                repo.view.get() == View::History
                    && other
                        .tip(repo)
                        .is_some_and(|tip| repo.selected.get() == Some(tip))
            }
        }
    };
    let current = {
        let target = target.clone();
        move || matches!(&target, Target::Branch(name) if repo.head.get() == *name)
    };
    let activate = {
        let target = target.clone();
        move || match &target {
            Target::View(view) => repo.view.set(*view),
            other => {
                if let Some(tip) = other.tip(repo) {
                    repo.show_commit(&tip);
                }
            }
        }
    };
    let checkout = {
        let target = target.clone();
        move || {
            if let Target::Branch(name) = &target {
                repo.checkout(name.clone());
            }
        }
    };
    let spoken = {
        let label = label.clone();
        let current = current.clone();
        move || {
            let note = meta.get();
            let head = if current() { ", checked out" } else { "" };
            if note.is_empty() {
                format!("{label}{head}")
            } else {
                format!("{label}{head}, {note}")
            }
        }
    };

    view! {
        control(
            node_ref = node,
            class = "gitc-side",
            tabindex = move || item.map_or(Focus::Sequential, |item| item.tabindex().get()),
            attr:data-selected = {let s = selected.clone(); move || on(s())},
            attr:data-current = {let c = current.clone(); move || on(c())},
            attr:data-nested = on(nested),
            attr:data-fresh = on(fresh),
            a11y:role = {Role::ListBoxOption},
            a11y:label = spoken,
            a11y:selected = selected,
            on:focus_in = move |_| {
                if let Some(item) = item {
                    item.activate()
                }
            },
            on:click = move |_| activate(),
            on:double_click = move |_| checkout()
        ) {
            // The checked-out branch wears a tick in place of its icon, in the same cell.
            stack(class = "gitc-swap gitc-side__icon") {
                box(class = "gitc-swap__face", attr:data-on = {let c = current.clone(); move || on(!c())}) {
                    Lucide(icon = icon)
                }
                box(class = "gitc-swap__face", attr:data-on = {let c = current.clone(); move || on(c())}) {
                    Lucide(icon = lucide::CIRCLE_CHECK)
                }
            }
            text(class = "gitc-side__name") {{label}}
            text(class = "gitc-side__meta") {{move || meta.get()}}
        }
    }
}
