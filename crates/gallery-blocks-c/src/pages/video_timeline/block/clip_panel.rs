use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::bin_row::kind_icon;
use super::clip::Fx;
use super::editor::Editor;
use super::media::Kind;
use super::panel_section::PanelSectionProps;
use super::scrub_field::ScrubFieldProps;
use super::settings::{ANGLE, OPACITY, PAN, POSITION, SPEED, VOLUME, ZOOM, setting};
use super::timecode;

/// The inspector for the selected clip: its picture's transform, opacity and speed, and its
/// sound's volume and pan. A sound clip disables the picture's fields, and a title the sound's.
#[component]
pub fn ClipPanel(editor: Editor) -> impl IntoView {
    let selected = Memo::new(move |_| editor.selected.get().and_then(|id| editor.clip(id)));
    let picture = Memo::new(move |_| editor.picture_clip());
    let sound = Memo::new(move |_| editor.sound_clip());
    // Titles are generated; they have no speed to change.
    let timed = Memo::new(move |_| selected.get().filter(|c| c.media().kind != Kind::Title));
    let done = UnsyncCallback::new(move |()| editor.settle());
    let (x, set_x) = setting(editor, picture, |f| f.x, |f, v| f.x = v, false);
    let (y, set_y) = setting(editor, picture, |f| f.y, |f, v| f.y = v, false);
    let (zoom, set_zoom) = setting(editor, picture, |f| f.zoom, |f, v| f.zoom = v, false);
    let (angle, set_angle) = setting(
        editor,
        picture,
        |f| f.rotation,
        |f, v| f.rotation = v,
        false,
    );
    let (opacity, set_opacity) =
        setting(editor, picture, |f| f.opacity, |f, v| f.opacity = v, false);
    let (speed, set_speed) = setting(editor, timed, |f| f.speed, |f, v| f.speed = v, true);
    let (volume, set_volume) = setting(editor, sound, |f| f.volume, |f, v| f.volume = v, false);
    let (pan, set_pan) = setting(editor, sound, |f| f.pan, |f, v| f.pan = v, false);

    let name = move || selected.with(|c| c.map_or("", |c| c.media().name));
    let meta = move || {
        selected.get().map_or_else(String::new, |c| {
            format!(
                "{} · {} · {}",
                c.track.code(),
                timecode::record(c.start),
                timecode::span(c.len)
            )
        })
    };
    let icon = move || {
        selected.get().map(|c| {
            view! { Lucide(icon = kind_icon(c.media().kind), size = IconSize::Sm) }.into_view()
        })
    };
    let reset = move |_: &mut EventCx<'_, events::Click>| {
        for clip in [picture.get_untracked(), sound.get_untracked()]
            .into_iter()
            .flatten()
        {
            editor.reset_fx(clip.id);
        }
    };
    let pristine = Signal::derive_local(move || {
        [picture.get(), sound.get()]
            .into_iter()
            .flatten()
            .all(|c| c.fx == Fx::default())
    });

    view! {
        column(class = "vt-panel vt-panel--clip") {
            row(class = "vt-panel__head") {
                box(class = "vt-panel__icon") {{icon}}
                column(class = "vt-panel__titles") {
                    text(class = "vt-panel__name") {{move || name()}}
                    text(class = "vt-panel__meta") {{move || meta()}}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "vt-panel__reset",
                    disabled = pristine,
                    on:click = reset
                ) {
                    Lucide(icon = lucide::ROTATE_CCW, size = IconSize::Sm)
                    "Reset"
                }
            }
            PanelSection(title = "Transform") {
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Position"}
                    ScrubField(value = x, set = set_x, done = done, name = "Position X", letter = "X", format = POSITION)
                    ScrubField(value = y, set = set_y, done = done, name = "Position Y", letter = "Y", format = POSITION)
                }
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Zoom"}
                    ScrubField(value = zoom, set = set_zoom, done = done, name = "Zoom", letter = "Z", format = ZOOM)
                    ScrubField(value = angle, set = set_angle, done = done, name = "Rotation", letter = "R", format = ANGLE)
                }
            }
            PanelSection(title = "Composite and speed") {
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Opacity"}
                    ScrubField(value = opacity, set = set_opacity, done = done, name = "Opacity", letter = "O", format = OPACITY)
                }
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Speed"}
                    ScrubField(value = speed, set = set_speed, done = done, name = "Speed", letter = "S", format = SPEED)
                }
            }
            PanelSection(title = "Audio") {
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Mix"}
                    ScrubField(value = volume, set = set_volume, done = done, name = "Volume", letter = "V", format = VOLUME)
                    ScrubField(value = pan, set = set_pan, done = done, name = "Pan", letter = "P", format = PAN)
                }
            }
        }
    }
}
