use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::clip_picture::ClipPictureProps;
use super::editor::Editor;
use super::hit::Side;
use super::media::Kind;
use super::pointer::flag;

/// One clip in the lanes, placed by `transform` at its start and as wide as it is long. It
/// only draws; the lanes hit-test and drag it. Its own memo of the clip means another clip's
/// edit does not wake it.
#[component]
pub fn ClipBlock(editor: Editor, id: u32) -> impl IntoView {
    let clip = Memo::new(move |_| editor.clip(id));
    let kind = clip.get_untracked().map_or(Kind::Video, |c| c.media().kind);
    // A clip keeps its kind of track, so its colour is fixed when it appears: the sound of a
    // picture is sound.
    let on_video = clip.get_untracked().is_some_and(|c| c.track.is_video());
    let kind_name = match kind {
        _ if !on_video => "audio",
        Kind::Title => "title",
        Kind::Video | Kind::Audio => "video",
    };
    let name = clip.get_untracked().map_or("", |c| match kind {
        Kind::Title => c.media().lines[0],
        _ => c.media().name,
    });
    let place = move || {
        let start = clip.with(|c| c.map(|c| c.start))?;
        Some(format!(
            "translateX({}px)",
            (start as f64 * editor.ppf.get()).round()
        ))
    };
    let width = move || {
        let len = clip.with(|c| c.map(|c| c.len))?;
        Some(format!(
            "{}px",
            (len as f64 * editor.ppf.get()).round().max(2.0)
        ))
    };
    let track = move || clip.with(|c| c.map(|c| c.track.code().to_owned()));
    // Off: on a hidden or muted track, or not on the soloed one.
    let off = move || {
        let Some(t) = clip.with(|c| c.map(|c| c.track)) else {
            return false;
        };
        editor.lanes.with(|lanes| {
            let lane = lanes[t.index()];
            let soloing = lanes.iter().any(|l| l.solo);
            lane.hidden || lane.muted || (!t.is_video() && soloing && !lane.solo)
        })
    };
    let linked = move || clip.with(|c| c.is_some_and(|c| c.link.is_some()));
    let speed = move || {
        clip.with(|c| {
            c.filter(|c| c.fx.speed != 100.0)
                .map(|c| format!("{:.0}%", c.fx.speed))
        })
    };

    // The end under the pointer, or being trimmed, lights up as a handle.
    let hot = move |side: Side| flag(editor.edge.get() == Some((id, side)));

    view! {
        box(
            class = "vt-clip",
            attr:data-kind = kind_name,
            attr:data-track = track,
            attr:data-selected = move || flag(editor.is_selected(id)),
            attr:data-active = move || flag(editor.active.with(|a| a.contains(&id))),
            attr:data-off = move || flag(off()),
            style:transform = place,
            style:width = width
        ) {
            row(class = "vt-clip__label") {
                box(class = "vt-clip__link", attr:data-shown = move || flag(linked())) {
                    Lucide(icon = lucide::LINK, size = IconSize::Sm)
                }
                text(class = "vt-clip__name") {{name}}
                text(class = "vt-clip__speed") {{move || speed()}}
            }
            ClipPicture(editor = editor, clip = clip)
            box(class = "vt-clip__edge vt-clip__edge--head", attr:data-hot = move || hot(Side::Head))
            box(class = "vt-clip__edge vt-clip__edge--tail", attr:data-hot = move || hot(Side::Tail))
        }
    }
}
