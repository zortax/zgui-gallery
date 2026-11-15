use zgui::prelude::*;
use zgui::{component, view};

use super::kb::Kb;

/// The height of one tag row, in CSS pixels.
const ROW: f32 = 28.0;

/// Every tag in the vault with the number of notes that have it, the most used first, and the
/// open note's own tags lit. Pressing one opens the quick switcher on the notes that have it.
///
/// A tag typed into a note can change the order. Rows have one height and are placed at their
/// index with a transform, so a tag that climbs the list slides there.
#[component]
pub fn TagList(kb: Kb) -> impl IntoView {
    let tags = move || kb.index.with(|index| index.tag_counts());
    let height = move || Some(format!("{}px", tags().len() as f32 * ROW));
    view! {
        scroll(class = "kb-side__scroll") {
            column(class = "kb-tags") {
                text(class = "kb-side__caption") {{move || format!("{} tags", tags().len())}}
                box(class = "kb-tags__rows", style:height = height) {
                    for entry in move || tags(), key = |entry: &(String, usize)| entry.0.clone() {
                        TagRow(kb = kb, tag = entry.0)
                    }
                }
            }
        }
    }
}

#[component]
fn TagRow(kb: Kb, tag: String) -> impl IntoView {
    let query = format!("#{tag}");
    let name = StoredValue::new_local(tag.clone());
    let count = move || {
        name.with_value(|name| {
            kb.index
                .with(|index| index.tags.values().filter(|t| t.contains(name)).count())
        })
        .to_string()
    };
    let here = move || {
        let id = kb.active.get();
        name.with_value(|name| {
            kb.index.with(|i| {
                id.and_then(|id| i.tags.get(&id))
                    .is_some_and(|t| t.contains(name))
            })
        })
    };
    let top = move || {
        let at = name.with_value(|name| {
            kb.index
                .with(|i| i.tag_counts().iter().position(|(t, _)| t == name))
        });
        at.map(|at| format!("translateY({}px)", at as f32 * ROW))
    };
    view! {
        control(
            class = "kb-tag",
            style:transform = top,
            attr:data-here = move || here().then(|| "true".to_owned()),
            tabindex = Focus::Sequential,
            a11y:role = {Role::Link},
            a11y:label = format!("Notes tagged {tag}"),
            on:click = move |_| kb.open_switcher(&query)
        ) {
            text(class = "kb-tag__hash") {"#"}
            text(class = "kb-tag__name") {{tag.clone()}}
            text(class = "kb-tag__count") {{count}}
        }
    }
}
