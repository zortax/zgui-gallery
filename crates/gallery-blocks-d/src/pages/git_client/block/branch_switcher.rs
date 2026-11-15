use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::repo::Repo;
use super::sidebar::arrows;

/// Which branch is checked out, as a combobox: type to narrow the branches, choose one to
/// check it out.
///
/// The choice is controlled: choosing writes nothing itself and asks the repository to check
/// the branch out, which takes a moment, and the field follows `HEAD` when it moves.
#[component]
pub fn BranchSwitcher(repo: Repo) -> impl IntoView {
    let value = Binding::controlled(repo.head, move |name: String| {
        if !name.is_empty() {
            repo.checkout(name);
        }
    });

    view! {
        row(class = "gitc-switcher") {
            box(class = "gitc-switcher__icon") { Lucide(icon = lucide::GIT_BRANCH) }
            Combobox(value = value) {
                ComboboxInput(
                    placeholder = "Switch branch",
                    label = "Checked-out branch",
                    class = "gitc-switcher__input",
                    disabled = Signal::derive_local(move || repo.busy())
                )
                ComboboxContent(class = "gitc-switcher__list") {
                    BranchOptions(repo = repo)
                    ComboboxEmpty {"No branch by that name"}
                }
            }
        }
    }
}

/// The local branches. The list follows the repository, so a branch made since the page opened
/// is an option too, also in the hidden catalogue that tells the closed field what it reads as.
#[component]
fn BranchOptions(repo: Repo) -> impl IntoView {
    let names = move || {
        repo.branches
            .with(|b| b.iter().map(|b| b.name.clone()).collect::<Vec<_>>())
    };
    view! {
        ComboboxGroup {
            ComboboxLabel {"Local branches"}
            for name in move || names(), key = |name: &String| name.clone() {
                BranchOption(repo = repo, name = name)
            }
        }
    }
}

/// One branch, with where it stands against its upstream.
#[component]
fn BranchOption(repo: Repo, name: String) -> impl IntoView {
    let meta = {
        let name = name.clone();
        move || match repo.ahead_behind(&name) {
            None => "local".to_owned(),
            counts => arrows(counts),
        }
    };
    view! {
        ComboboxItem(value = name.clone(), class = "gitc-switcher__option") {
            text(class = "gitc-switcher__name") {{name.clone()}}
            text(class = "gitc-switcher__meta") {{meta.clone()}}
        }
    }
}
