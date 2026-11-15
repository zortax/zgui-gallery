use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::author_avatar::AuthorAvatarProps;
use super::commit::Commit;
use super::repo::Repo;
use super::time;

/// Who wrote the selected commit and when, its hash and parents, and its message.
///
/// The facts sit in a grid of fixed rows, so a merge's second parent or a long name changes
/// nothing below them; the message scrolls in its own region.
#[component]
pub fn CommitMeta(repo: Repo) -> impl IntoView {
    view! {
        column(class = "gitc-meta") {{
            move || repo.selected_commit().map(|commit| view! { CommitFacts(repo = repo, commit = commit) }.into_view())
        }}
    }
}

#[component]
fn CommitFacts(repo: Repo, commit: Commit) -> impl IntoView {
    let clipboard = try_use_clipboard();
    let author = commit.author();
    let hash = commit.hash.clone();
    let parents = commit
        .parents
        .clone()
        .into_iter()
        .map(|parent| {
            let target = parent.clone();
            view! {
                Button(
                    variant = ButtonVariant::Link,
                    size = ButtonSize::Xs,
                    class = "gitc-meta__parent",
                    a11y:label = format!("Show parent {}", &parent[..7]),
                    on:click = move |_| repo.show_commit(&target)
                ) {
                    {parent[..7].to_owned()}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let none = commit.parents.is_empty();

    view! {
        box(class = "gitc-meta__facts") {
            text(class = "gitc-meta__key") {"Author"}
            row(class = "gitc-meta__value") {
                AuthorAvatar(author = commit.author)
                text(class = "gitc-meta__name") {{author.name}}
                text(class = "gitc-meta__email") {{author.email}}
            }
            text(class = "gitc-meta__key") {"Date"}
            text(class = "gitc-meta__value gitc-meta__date") {{time::long(commit.time)}}
            text(class = "gitc-meta__key") {"Commit"}
            row(class = "gitc-meta__value") {
                text(class = "gitc-meta__hash") {{commit.hash[..12].to_owned()}}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "gitc-meta__copy",
                    a11y:label = "Copy the full hash",
                    on:click = move |_| {
                        if let Some(clipboard) = &clipboard {
                            clipboard.set_text(ClipboardKind::Standard, hash.as_str());
                        }
                        repo.toast(Toast::new("Hash copied").kind(ToastKind::Success));
                    }
                ) {
                    Lucide(icon = lucide::COPY, size = IconSize::Sm)
                }
            }
            text(class = "gitc-meta__key") {{if commit.is_merge() { "Parents" } else { "Parent" }}}
            row(class = "gitc-meta__value gitc-meta__parents") {
                {parents}
                {none.then(|| view! { text(class = "gitc-meta__none") {"None, the root commit"} }.into_view())}
            }
        }
        column(class = "gitc-meta__message") {
            text(class = "gitc-meta__subject") {{commit.subject.clone()}}
            {(!commit.body.is_empty()).then(|| view! { text(class = "gitc-meta__body") {{commit.body.clone()}} }.into_view())}
        }
    }
}
