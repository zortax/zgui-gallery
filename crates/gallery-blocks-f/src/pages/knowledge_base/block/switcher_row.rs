use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::active_item::ActiveItem;
use super::kb::Kb;
use super::switcher::Hit;

/// One result of the quick switcher: the title with its matching letters marked, and the folder
/// the note is in. The pointer picks a row as it moves over it, as the arrows do.
#[component]
pub fn SwitcherRow(
    kb: Kb,
    hit: Hit,
    hits: Memo<Vec<Hit>>,
    pick: RwSignal<usize, LocalStorage>,
    item: ActiveItem,
    on_choose: UnsyncCallback<(usize, bool)>,
) -> impl IntoView {
    let id = hit.id;
    let index = move || {
        hits.with(|hits| hits.iter().position(|h| h.id == id))
            .unwrap_or(0)
    };
    let picked = move || pick.get() == index();
    let node = NodeRef::new();
    item.track(node, picked);
    // The title in runs, the matched letters apart from the rest.
    let title = kb.title(id);
    let mut runs: Vec<(bool, String)> = Vec::new();
    for (at, c) in title.chars().enumerate() {
        let matched = hit.matched.contains(&at);
        match runs.last_mut() {
            Some((m, run)) if *m == matched => run.push(c),
            _ => runs.push((matched, c.to_string())),
        }
    }
    let runs = runs
        .into_iter()
        .map(|(matched, run)| {
            let class = if matched {
                "kb-hit__match"
            } else {
                "kb-hit__plain"
            };
            view! { text(class = class) {{run}} }.into_view()
        })
        .collect::<Vec<_>>();
    let place = kb.location(id).unwrap_or_else(|| "Workshop".to_owned());

    view! {
        row(
            node_ref = node,
            class = "kb-hit",
            attr:data-picked = move || picked().then(|| "true".to_owned()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = title.clone(),
            a11y:selected = picked,
            on:pointer_move = move |_| {
                if !picked() {
                    pick.set(index());
                }
            },
            on:click = move |ev| on_choose.run((index(), ev.modifiers.primary()))
        ) {
            Lucide(icon = lucide::FILE_TEXT, size = IconSize::Sm, class = "kb-hit__icon")
            box(class = "kb-hit__title") {{runs}}
            text(class = "kb-hit__place") {{place}}
        }
    }
}
