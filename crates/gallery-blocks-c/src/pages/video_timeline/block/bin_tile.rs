use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::bin_row::kind_icon;
use super::bin_source::BinSourceProps;
use super::data::MEDIA;
use super::editor::Editor;
use super::thumb::ThumbProps;
use super::timecode;

/// A source in the grid view: a larger poster frame with its length over it, and its name.
#[component]
pub fn BinTile(editor: Editor, media: usize) -> impl IntoView {
    let m = &MEDIA[media];
    view! {
        BinSource(editor = editor, media = media, label = m.name, class = "vt-bin-tile") {
            box(class = "vt-bin-tile__poster") {
                Thumb(media = media, class = "vt-bin-tile__thumb")
                row(class = "vt-bin-tile__badge") {
                    Lucide(icon = kind_icon(m.kind), size = IconSize::Sm)
                    text {{timecode::span(m.frames)[3..].to_owned()}}
                }
            }
            text(class = "vt-bin-tile__name") {{m.name}}
        }
    }
}
