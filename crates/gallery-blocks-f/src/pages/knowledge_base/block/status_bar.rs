use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::kb::Kb;
use super::scan::counts;

/// How many words a minute a reading time is worked out at.
const WORDS_PER_MINUTE: usize = 200;

/// Thousands with a comma: 1,874.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// "1 word", "312 words", "1,874 characters".
fn counted(n: usize, what: &str) -> String {
    match n {
        1 => format!("1 {what}"),
        n => format!("{} {what}s", grouped(n)),
    }
}

/// The vault on the left; the open note's backlinks, words, characters and reading time on the
/// right. Every number has a slot of its own, wide enough for its largest value, so a count
/// that grows while typing never moves its neighbours.
#[component]
pub fn StatusBar(kb: Kb) -> impl IntoView {
    let stats = move || {
        kb.active
            .get()
            .map(|id| counts(&kb.text(id)))
            .unwrap_or_default()
    };
    let backlinks = move || kb.active.get().map_or(0, |id| kb.backlink_count(id));
    let minutes = move || {
        let words = stats().0;
        if words == 0 {
            0
        } else {
            words.div_ceil(WORDS_PER_MINUTE)
        }
    };
    view! {
        row(class = "kb-status") {
            row(class = "kb-status__vault") {
                Lucide(icon = lucide::VAULT, size = IconSize::Sm)
                text {"Workshop"}
                text(class = "kb-status__sep") {"·"}
                text(class = "kb-status__value") {{move || format!("{} notes", kb.note_count())}}
            }
            spacer()
            Stat(
                icon = lucide::LINK_2,
                which = "links",
                value = Signal::derive_local(move || counted(backlinks(), "backlink"))
            )
            Stat(which = "words", value = Signal::derive_local(move || counted(stats().0, "word")))
            Stat(which = "chars", value = Signal::derive_local(move || counted(stats().1, "character")))
            Stat(
                icon = lucide::BOOK_OPEN,
                which = "read",
                value = Signal::derive_local(move || format!("{} min read", minutes()))
            )
        }
    }
}

#[component]
fn Stat(
    #[prop(optional)] icon: Option<&'static str>,
    which: &'static str,
    value: Signal<String, LocalStorage>,
) -> impl IntoView {
    view! {
        row(class = "kb-stat", attr:data-stat = {Some(which.to_owned())}) {
            {icon.map(|icon| view! { Lucide(icon = icon, size = IconSize::Sm) }.into_view())}
            text(class = "kb-stat__value") {{move || value.get()}}
        }
    }
}
