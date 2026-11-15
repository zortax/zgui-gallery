use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::repo::Repo;

/// "Branch": a popover that names a new branch at the checked-out commit.
#[component]
pub fn NewBranch(repo: Repo) -> impl IntoView {
    let open = RwSignal::new_local(false);

    view! {
        Popover(open = open) {
            PopoverTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "gitc-op gitc-op--branch") {
                Lucide(icon = lucide::GIT_BRANCH_PLUS)
                "Branch"
            }
            PopoverContent(class = "gitc-newbranch", placement = Placement::new(Side::Bottom, Align::End)) {
                NewBranchForm(repo = repo, open = open)
            }
        }
    }
}

/// The form inside, rebuilt each time the popover opens, so it starts empty.
///
/// The line under the field is always there: where the branch will start, or why the name
/// cannot be used. Create is disabled rather than hidden while the name is not usable.
#[component]
fn NewBranchForm(repo: Repo, open: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let name = RwSignal::new_local(String::new());
    let switch = RwSignal::new_local(Checked::Yes);
    let problem = move || repo.branch_name_problem(&name.get());
    let hint = move || {
        let typed = !name.with(|n| n.trim().is_empty());
        match (problem(), repo.busy()) {
            (Some(why), _) if typed => why.to_owned(),
            (_, true) => "Wait for the running operation to finish".to_owned(),
            _ => {
                let at = repo
                    .head_tip()
                    .map(|t| t[..7].to_owned())
                    .unwrap_or_default();
                format!("Starts at {at} on {}", repo.head.get())
            }
        }
    };
    let bad = move || !name.with(|n| n.trim().is_empty()) && problem().is_some();
    let blocked = Signal::derive_local(move || problem().is_some() || repo.busy());
    let create = move || {
        if blocked.get_untracked() {
            return;
        }
        repo.create_branch(
            name.get_untracked().trim().to_owned(),
            switch.get_untracked() == Checked::Yes,
        );
        open.set(false);
    };

    view! {
        PopoverHeader {
            PopoverTitle {"New branch"}
            PopoverDescription {"Branch off the commit that is checked out."}
        }
        column(class = "gitc-newbranch__form") {
            Input(
                value = name,
                placeholder = "feature/prefix-filters",
                label = "Branch name",
                invalid = Signal::derive_local(bad),
                class = "gitc-newbranch__input",
                on:key_down = move |ev| {
                    if matches!(ev.key, Key::Named(NamedKey::Enter)) {
                        create();
                        ev.prevent_default();
                    }
                }
            )
            text(
                class = "gitc-newbranch__hint",
                attr:data-bad = move || bad().then(|| "true".to_owned())
            ) {{move || hint()}}
            label(class = "gitc-newbranch__switch") {
                Checkbox(checked = switch)
                text {"Check out the new branch"}
            }
            row(class = "gitc-newbranch__actions") {
                PopoverClose(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {"Cancel"}
                Button(
                    size = ButtonSize::Sm,
                    class = "gitc-newbranch__create",
                    disabled = blocked,
                    on:click = move |_| create()
                ) {
                    "Create branch"
                }
            }
        }
    }
}
