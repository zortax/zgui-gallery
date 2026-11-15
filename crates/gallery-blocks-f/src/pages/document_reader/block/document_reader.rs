use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::hints::{ToolHintProps, ZoomReadoutProps};
use super::keys::on_key;
use super::note_editor::NoteEditorProps;
use super::presentation::PresentationProps;
use super::reader::Reader;
use super::search_bar::SearchBarProps;
use super::sidebar::SidebarProps;
use super::toolbar::ToolbarProps;
use super::viewer::ViewerProps;

/// A PDF reader in the manner of Preview or Evince: a twelve-page paper as fixed sheets of
/// paper in one scrolling column, thumbnails, the outline and the annotations in a sidebar,
/// zoom that keeps the point under the pointer, rotation, find, a highlighter, sticky notes and
/// a presentation mode.
#[component]
pub fn DocumentReader() -> impl IntoView {
    install_stylesheet("block-document-reader", include_str!("block.css"));
    let reader = Reader::new();

    // The shortcuts work from anywhere in the block, also before anything in the window has
    // focus: a window shortcut routes unfocused keys to the root. The guard is renewed whenever
    // the root is bound, and dropped with the component.
    let root = NodeRef::new();
    let shortcut = StoredValue::new_local(None::<WindowShortcut>);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    view! {
        column(class = "reader", node_ref = root, on:key_down = move |ev| on_key(reader, ev)) {
            Toolbar(reader = reader)
            row(class = "reader-body") {
                Sidebar(reader = reader)
                // The find bar and the pills float over the pages, so they move nothing.
                box(class = "reader-stage") {
                    Viewer(reader = reader)
                    SearchBar(reader = reader)
                    ToolHint(reader = reader)
                    ZoomReadout(reader = reader)
                }
            }
            Presentation(reader = reader)
        }
        NoteEditor(reader = reader)
    }
}
