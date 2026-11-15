use zgui::component;
use zgui::elements::kurbo::Affine;
use zgui::prelude::*;

use super::clip::Clip;
use super::editor::Editor;
use super::media::Kind;
use super::strip::{self, TILE_H};

/// What fills a clip on the timeline: thumbnails for picture, the waveform for sound. The
/// shapes are built once, when the clip appears; each draw puts the same shapes back under a
/// view transform made from the zoom, the clip's in point, speed and volume and the canvas
/// height, so a zoom, a trim or a fader move builds no geometry.
#[component]
pub fn ClipPicture(editor: Editor, clip: Memo<Option<Clip>>) -> impl IntoView {
    let Some(first) = clip.get_untracked() else {
        return AnyView::new(());
    };
    let media = first.media();
    if media.kind == Kind::Title {
        return AnyView::new(());
    }
    // A clip on a sound track shows the sound, whether the source is a recording or the sound
    // of a picture.
    let sound = !first.track.is_video();
    let shapes = if sound {
        strip::waveform(media)
    } else {
        strip::filmstrip(media)
    };
    // Only what the transform is made from, so another clip's edit wakes nothing here.
    let placing = Memo::new(move |_| clip.with(|c| c.map(|c| (c.src_in, c.fx.speed, c.fx.volume))));
    let class = if sound {
        "vt-clip__wave"
    } else {
        "vt-clip__thumbs"
    };
    AnyView::new(
        zgui::elements::canvas()
            .class(class)
            .draw(move |cx| {
                let height = f64::from(cx.size.height.0);
                let transform = if sound {
                    let Some((src_in, speed, volume)) = placing.get() else {
                        return;
                    };
                    // A source frame is `ppf / speed` pixels; the level scales with the volume.
                    let across = editor.ppf.get() * 100.0 / speed;
                    let gain = 10_f64.powf(volume / 40.0).min(1.2);
                    let down = height / 2.0 * 0.92 * gain;
                    Affine::new([
                        across,
                        0.0,
                        0.0,
                        down,
                        -(src_in as f64) * across,
                        height / 2.0,
                    ])
                } else {
                    Affine::scale(height / TILE_H)
                };
                for shape in &shapes {
                    cx.scene.push(shape.clone());
                }
                cx.scene.set_transform(transform);
            })
            .into_view(),
    )
}
