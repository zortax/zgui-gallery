use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::bin_source::BinSourceProps;
use super::data::MEDIA;
use super::editor::Editor;
use super::media::Kind;
use super::thumb::ThumbProps;
use super::timecode;

/// The icon for a kind of source.
pub fn kind_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Video => lucide::FILM,
        Kind::Audio => lucide::AUDIO_LINES,
        Kind::Title => lucide::TYPE,
    }
}

/// A source in the list view: its poster frame, name, kind and length.
#[component]
pub fn BinRow(editor: Editor, media: usize) -> impl IntoView {
    let m = &MEDIA[media];
    view! {
        BinSource(editor = editor, media = media, label = m.name, class = "vt-bin-row") {
            Thumb(media = media, class = "vt-bin-row__thumb")
            column(class = "vt-bin-row__text") {
                text(class = "vt-bin-row__name") {{m.name}}
                row(class = "vt-bin-row__meta") {
                    Lucide(icon = kind_icon(m.kind), size = IconSize::Sm)
                    text(class = "vt-bin-row__length") {{timecode::span(m.frames)}}
                }
            }
        }
    }
}
