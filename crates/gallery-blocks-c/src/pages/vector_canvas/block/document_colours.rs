use zgui::prelude::*;
use zgui::{component, view};

use super::shape::Rgb;
use super::studio::Studio;

/// How many colours the grid has room for.
const SLOTS: usize = 12;

/// The colours the document paints with, most used first, in a grid of fixed slots. Clicking
/// one selects every layer that uses it.
#[component]
pub fn DocumentColours(studio: Studio) -> impl IntoView {
    let used = Memo::new(move |_| {
        studio.shapes.with(|shapes| {
            let mut counts: Vec<(Rgb, usize)> = Vec::new();
            for rgb in shapes.iter().flat_map(|s| [s.fill, s.stroke]).flatten() {
                match counts.iter_mut().find(|(c, _)| *c == rgb) {
                    Some((_, n)) => *n += 1,
                    None => counts.push((rgb, 1)),
                }
            }
            counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.0.cmp(&b.0.0)));
            counts
                .into_iter()
                .map(|(c, _)| c)
                .take(SLOTS)
                .collect::<Vec<_>>()
        })
    });
    let pick = move |rgb: Rgb| {
        let ids = studio.shapes.with_untracked(|shapes| {
            shapes
                .iter()
                .filter(|s| {
                    s.visible && !s.locked && (s.fill == Some(rgb) || s.stroke == Some(rgb))
                })
                .map(|s| s.id)
                .collect::<Vec<_>>()
        });
        studio.select_only(ids);
    };
    let slots = (0..SLOTS)
        .map(|slot| {
            let colour = move || used.with(|u| u.get(slot).copied());
            view! {
                control(
                    class = "vc-doc-colour",
                    tabindex = Focus::Sequential,
                    attr:data-empty = move || colour().is_none().then(|| "true".to_owned()),
                    style:background-color = move || colour().map(|c| c.css()),
                    a11y:role = {Role::Button},
                    a11y:label = move || colour().map_or_else(String::new, |c| format!("Select layers using #{}", c.hex())),
                    on:click = move |_| {
                        if let Some(rgb) = colour() {
                            pick(rgb);
                        }
                    }
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        box(class = "vc-doc-colours") {
            {slots}
        }
    }
}
