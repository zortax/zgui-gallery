use zgui::prelude::*;
use zgui::{component, view};

use super::emoji::{code_points, glyph};
use super::emoji_data::{CATEGORIES, EMOJIS, TONES};
use super::latch::latch;
use super::meta_row::MetaRowProps;
use super::state::{Current, Runner};

fn emoji(current: &Current) -> Option<usize> {
    match current {
        Current::Emoji(index) => Some(*index),
        _ => None,
    }
}

/// An emoji, large, in the skin tone it would be pasted in, with its shortcode and code points.
#[component]
pub fn EmojiPreview(runner: Runner) -> impl IntoView {
    let pick = latch(runner.current, emoji);
    let index = move || pick.get().unwrap_or(0);
    let pasted = move || glyph(index(), runner.tone.get());
    let tone = Signal::derive_local(move || {
        if EMOJIS[index()].toned {
            TONES[runner.tone.get()].1.to_owned()
        } else {
            "Not toned".to_owned()
        }
    });

    let shown = move || Some(runner.current.with(emoji).is_some().to_string());

    view! {
        column(class = "launcher-pv", attr:data-shown = shown) {
            box(class = "launcher-pv__emoji") {
                text {{move || pasted()}}
            }
            column(class = "launcher-pv__titles") {
                text(class = "launcher-pv__title") {{move || EMOJIS[index()].name}}
                text(class = "launcher-pv__subtitle launcher-pv__subtitle--mono") {{move || format!(":{}:", EMOJIS[index()].code)}}
            }
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {"Information"}
                MetaRow(label = "Category", value = Signal::derive_local(move || CATEGORIES[EMOJIS[index()].category].name.to_owned()))
                MetaRow(label = "Code points", value = Signal::derive_local(move || code_points(&pasted())))
                MetaRow(label = "Skin tone", value = tone)
            }
        }
    }
}
