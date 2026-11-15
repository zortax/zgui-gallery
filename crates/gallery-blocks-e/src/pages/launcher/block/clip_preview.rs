use zgui::prelude::*;
use zgui::{component, view};

use super::clips::Clip;
use super::color::{hsl, rgb};
use super::data::{ClipKind, Thumb};
use super::format::age;
use super::latch::latch;
use super::meta_row::meta_rows;
use super::state::{Current, Runner};
use super::thumbnail::ThumbnailProps;

fn clip(current: &Current) -> Option<Clip> {
    match current {
        Current::Clip(clip) => Some(clip.clone()),
        _ => None,
    }
}

/// A clipboard entry: the text itself, the colour as a swatch, the picture, or the page a link
/// goes to, above what is known about it. The four headers share one cell.
#[component]
pub fn ClipPreview(runner: Runner) -> impl IntoView {
    let pick = latch(runner.current, clip);
    let with =
        move |f: fn(&Clip) -> String| move || pick.with(|c| c.as_ref().map(f).unwrap_or_default());
    let kind = move || pick.with(|c| c.as_ref().map_or(ClipKind::Text, |c| c.kind));
    let shown = move |k: ClipKind| move || Some((kind() == k).to_string());
    let thumb = Signal::derive_local(move || {
        if with(|c| c.content.clone())().ends_with(".png") {
            Thumb::Mockup
        } else {
            Thumb::Photo
        }
    });
    let facts = move || {
        let Some(clip) = pick.get() else {
            return Vec::new();
        };
        let mut facts: Vec<(&'static str, String)> = match clip.kind {
            ClipKind::Text => vec![
                ("Characters", clip.content.chars().count().to_string()),
                ("Words", clip.content.split_whitespace().count().to_string()),
            ],
            ClipKind::Link => vec![(
                "Domain",
                clip.content
                    .split('/')
                    .nth(2)
                    .unwrap_or_default()
                    .to_owned(),
            )],
            ClipKind::Image => vec![("Dimensions", clip.caption.clone())],
            ClipKind::Color => {
                let (r, g, b) = rgb(&clip.content);
                let (h, s, l) = hsl((r, g, b));
                vec![
                    ("HEX", clip.content.clone()),
                    ("RGB", format!("{r}, {g}, {b}")),
                    ("HSL", format!("{h}°, {s} %, {l} %")),
                ]
            }
        };
        facts.push(("Source", clip.source.clone()));
        facts.push((
            "Copied",
            if clip.age == 0 {
                age(0)
            } else {
                format!("{} ago", age(clip.age))
            },
        ));
        meta_rows(facts, false)
    };

    let visible = move || Some(runner.current.with(clip).is_some().to_string());

    view! {
        column(class = "launcher-pv", attr:data-shown = visible) {
            stack(class = "launcher-pv__clip") {
                box(class = "launcher-pv__text", attr:data-shown = shown(ClipKind::Text)) {
                    text {{with(|c| c.content.clone())}}
                }
                column(class = "launcher-pv__page", attr:data-shown = shown(ClipKind::Link)) {
                    text(class = "launcher-pv__title") {{with(|c| c.caption.clone())}}
                    text(class = "launcher-pv__url") {{with(|c| c.content.clone())}}
                }
                box(class = "launcher-pv__picture", attr:data-shown = shown(ClipKind::Image)) {
                    Thumbnail(thumb = thumb)
                }
                column(
                    class = "launcher-pv__swatch",
                    attr:data-shown = shown(ClipKind::Color),
                    style:background-color = move || pick.with(|c| c.as_ref().filter(|c| c.kind == ClipKind::Color).map(|c| c.content.clone()))
                ) {
                    text(class = "launcher-pv__hex") {{with(|c| c.content.clone())}}
                }
            }
            column(class = "launcher-pv__section") {
                text(class = "launcher-pv__label") {{move || format!("{} · Information", kind().name())}}
                {move || facts()}
            }
        }
    }
}
