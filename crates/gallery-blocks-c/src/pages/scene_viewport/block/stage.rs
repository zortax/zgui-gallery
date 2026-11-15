use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::editor::{Drag, Editor};
use super::gizmo::GizmoProps;
use super::model::Pick;
use super::pick::object_at;
use super::pointer::{local, wheel_pixels};
use super::scene_canvas::SceneCanvas;
use super::shader::{Frame, SCENE, SceneParams, pack};
use super::stats::StatsProps;

/// A press on the stage, while the button is held.
#[derive(Copy, Clone)]
struct Gesture {
    drag: Drag,
    start: (f64, f64),
    last: (f64, f64),
    /// Moved far enough to be a drag rather than a click.
    moved: bool,
}

/// The stage: the shader's element, and over it the stats and the navigation gizmo.
///
/// The scene's state is packed into the shader's parameters by a memo, and an effect hands
/// each new block to the element and repaints it, so an orbit re-encodes the viewport and
/// nothing else. A press captures the pointer, so a drag goes on past the edge; the stage
/// releases it on the way up. A press that does not move picks the object under it.
#[component]
pub fn Stage(editor: Editor, node: NodeRef) -> impl IntoView {
    let (canvas, handle) = zgui::custom::custom(SceneCanvas {
        shader: SCENE.register(),
        params: SceneParams::default(),
    });
    let params = Memo::new(move |_| {
        editor.objects.with(|objects| {
            pack(&Frame {
                camera: editor.camera.get(),
                objects,
                world: editor.world.get(),
                shading: editor.shading.get(),
                selected: editor.selected_slot(),
                overlays: editor.overlays.get(),
            })
        })
    });
    let paint = RenderEffect::new(move |_| {
        let block = params.get();
        handle.update(|canvas| canvas.params = block);
        handle.repaint();
    });
    on_cleanup_local(move || drop(paint));

    let gesture = StoredValue::new_local(None::<Gesture>);
    let end = move || {
        gesture.set_value(None);
        editor.drag.set(None);
    };
    let flag = |on: bool| on.then(|| "true".to_owned());

    view! {
        box(
            node_ref = node,
            class = "sv-stage",
            tabindex = Focus::Sequential,
            a11y:label = "3D viewport",
            attr:data-drag = move || editor.drag.get().map(|d| match d {
                Drag::Orbit => "orbit".to_owned(),
                Drag::Pan => "pan".to_owned(),
            }),
            on:pointer_down = move |ev| {
                let primary = ev.button == Some(PointerButton::Primary);
                let middle = ev.button == Some(PointerButton::Middle);
                if !(primary || middle) {
                    return;
                }
                let Some(at) = local(node, ev.position) else { return };
                node.focus();
                ev.capture_pointer();
                let drag = if middle || ev.modifiers.shift() { Drag::Pan } else { Drag::Orbit };
                gesture.set_value(Some(Gesture { drag, start: at, last: at, moved: false }));
                editor.drag.set(Some(drag));
                editor.wake();
            },
            on:pointer_move = move |ev| {
                let Some(mut g) = gesture.get_value() else { return };
                let Some(at) = local(node, ev.position) else { return };
                let (dx, dy) = (at.0 - g.last.0, at.1 - g.last.1);
                g.last = at;
                g.moved |= (at.0 - g.start.0).hypot(at.1 - g.start.1) > 3.0;
                gesture.set_value(Some(g));
                if g.moved {
                    let camera = editor.camera.get_untracked();
                    editor.set_camera(match g.drag {
                        Drag::Orbit => camera.orbit(dx, dy),
                        Drag::Pan => camera.pan(dx, dy, editor.viewport.get_untracked().1),
                    });
                }
            },
            on:pointer_up = move |ev| {
                ev.release_pointer();
                let Some(g) = gesture.get_value() else { return };
                if !g.moved && g.drag == Drag::Orbit {
                    let (w, h) = editor.viewport.get_untracked();
                    let ndc = ((2.0 * g.last.0 - w) / h, (h - 2.0 * g.last.1) / h);
                    let hit = editor.objects.with_untracked(|all| {
                        object_at(editor.camera.get_untracked(), all, ndc)
                    });
                    editor.select(hit.map_or(Pick::Nothing, Pick::Object));
                }
                end();
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                end();
            },
            on:wheel = move |ev| {
                let (_, dy) = wheel_pixels(ev.delta);
                ev.prevent_default();
                ev.stop_propagation();
                editor.zoom(-dy / 40.0);
            }
        ) {
            {canvas.class("sv-stage__canvas").into_view()}
            box(class = "sv-stage__overlays", attr:data-on = move || flag(editor.overlays.get())) {
                Stats(editor = editor)
            }
            Gizmo(editor = editor)
        }
    }
}
