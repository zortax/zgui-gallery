use zgui::prelude::*;
use zgui::{component, view};

use super::data::SWATCHES;
use super::shape::Rgb;
use super::studio::Studio;

/// The colours a fill or a stroke can take, as a grid of swatches with a "none" swatch first.
/// `PopoverContent` rebuilds its children each time it opens, so they are built here rather
/// than captured.
#[component]
pub fn SwatchGrid(
    studio: Studio,
    name: &'static str,
    write: fn(Studio, Option<Rgb>),
) -> impl IntoView {
    let pick = move |rgb: Option<Rgb>| {
        write(studio, rgb);
        studio.commit();
    };
    let cells = std::iter::once(None)
        .chain(SWATCHES.into_iter().map(|c| Some(Rgb(c))))
        .map(|rgb| {
            let label = rgb.map_or_else(|| format!("No {}", name.to_lowercase()), |c| c.css());
            view! {
                control(
                    class = "vc-swatch",
                    tabindex = Focus::Sequential,
                    attr:data-none = rgb.is_none().then(|| "true".to_owned()),
                    style:background-color = rgb.map(|c| c.css()),
                    a11y:role = {Role::Button},
                    a11y:label = label,
                    on:click = move |_| pick(rgb),
                    on:key_down = move |ev| {
                        if ev.key == Key::Named(NamedKey::Enter) {
                            pick(rgb);
                        }
                    }
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        column(class = "vc-swatches__panel") {
            text(class = "vc-swatches__title") {{name}}
            box(class = "vc-swatches__grid") {
                {cells}
            }
        }
    }
}
