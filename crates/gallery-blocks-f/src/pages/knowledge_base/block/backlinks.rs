use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::index::Mention;
use super::kb::Kb;

/// The notes that link to the open one, each with the lines that mention it. Pressing a line
/// opens that note with the caret on it.
#[component]
pub fn Backlinks(kb: Kb) -> impl IntoView {
    let links = move || {
        kb.active
            .get()
            .map(|id| kb.backlinks(id))
            .unwrap_or_default()
    };
    let count = move || links().len();
    let empty = move || count() == 0;
    view! {
        scroll(class = "kb-side__scroll") {
            column(class = "kb-backlinks") {
                text(class = "kb-side__caption") {{move || match count() {
                    1 => "1 linked mention".to_owned(),
                    n => format!("{n} linked mentions"),
                }}}
                for link in move || links(), key = |link: &(u32, Vec<Mention>)| link.clone() {
                    BacklinkCard(kb = kb, from = link.0, mentions = link.1)
                }
                column(class = "kb-side__empty", attr:data-shown = move || empty().then(|| "true".to_owned())) {
                    Lucide(icon = lucide::LINK_2, size = IconSize::Md)
                    text {"No other note links here yet"}
                }
            }
        }
    }
}

#[component]
fn BacklinkCard(kb: Kb, from: u32, mentions: Vec<Mention>) -> impl IntoView {
    let lines = mentions
        .into_iter()
        .map(|mention| {
            let line = mention.line;
            view! {
                control(
                    class = "kb-backlink__line",
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::Link},
                    on:click = move |ev| {
                        if ev.modifiers.primary() {
                            kb.open_in_tab(from);
                        } else {
                            kb.open_at(from, line);
                        }
                    }
                ) {
                    text {{mention.before}}
                    text(class = "kb-backlink__mark") {{mention.link}}
                    text {{mention.after}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        column(class = "kb-backlink") {
            row(class = "kb-backlink__head") {
                Lucide(icon = lucide::FILE_TEXT, size = IconSize::Sm)
                text(class = "kb-backlink__title") {{move || kb.title(from)}}
            }
            {lines}
        }
    }
}
