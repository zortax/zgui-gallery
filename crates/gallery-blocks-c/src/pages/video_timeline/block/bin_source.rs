use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;
use super::pointer::local;

/// How far the pointer travels before a press on a source becomes a drag, in pixels.
const SLOP: f32 = 4.0;

/// A source in the bin that can be dragged onto the timeline. It captures the pointer once the
/// drag starts and reports where the pointer is, in the editor and over the lanes; Enter puts
/// the source in at the playhead.
#[component]
pub fn BinSource(
    editor: Editor,
    media: usize,
    #[prop(into)] label: String,
    #[prop(into, optional)] class: Classes,
    children: Children,
) -> impl IntoView {
    let press = StoredValue::new_local(None::<(f32, f32)>);
    let dragging = RwSignal::new_local(false);
    view! {
        control(
            class = class,
            tabindex = Focus::Sequential,
            a11y:label = label,
            a11y:description = "Drag onto the timeline, or press Enter to place it at the playhead",
            attr:data-dragging = move || dragging.get().then(|| "true".to_owned()),
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    press.set_value(Some((ev.position.x.0, ev.position.y.0)));
                }
            },
            on:pointer_move = move |ev| {
                let Some((x0, y0)) = press.get_value() else { return };
                if !dragging.get_untracked() {
                    if (ev.position.x.0 - x0).abs() + (ev.position.y.0 - y0).abs() < SLOP {
                        return;
                    }
                    ev.capture_pointer();
                    dragging.set(true);
                } else if editor.bin_drag.with_untracked(Option::is_none) {
                    // Escape called the drag off; the rest of it, to the release, does nothing.
                    return;
                }
                let Some(at) = local(editor.root, ev.position) else { return };
                let over = local(editor.lanes_node, ev.position).filter(|&(x, y)| {
                    let width = editor.width.get_untracked();
                    x >= 0.0 && x < width && y >= 0.0 && editor.track_at(y).is_some()
                });
                editor.bin_move(media, at, over, ev.modifiers.shift());
            },
            on:pointer_up = move |ev| {
                press.set_value(None);
                if dragging.get_untracked() {
                    ev.release_pointer();
                    dragging.set(false);
                    editor.bin_drop();
                }
            },
            on:pointer_cancel = move |ev| {
                press.set_value(None);
                ev.release_pointer();
                dragging.set(false);
                editor.bin_cancel();
            },
            on:key_down = move |ev| {
                if ev.key == Key::Named(NamedKey::Enter) {
                    editor.place_at_playhead(media);
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            {children.into_view_once()}
        }
    }
}
