use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::clip::{Lane, Track};
use super::editor::Editor;
use super::pointer::flag;

/// What a switch shows: a letter, the same either way, or one icon off and another on.
#[derive(Copy, Clone)]
pub enum Face {
    Letter(&'static str),
    Icons(&'static str, &'static str),
}

/// One of a track header's switches. An icon switch's two faces share one cell, so flipping it
/// never changes its size; a letter switch shows its state by its fill alone.
#[component]
pub fn LaneSwitch(
    editor: Editor,
    track: Track,
    label: &'static str,
    read: fn(&Lane) -> bool,
    flip: fn(&mut Lane),
    face: Face,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let on = move || editor.lanes.with(|l| read(&l[track.index()]));
    let pressed = Binding::controlled(Signal::derive_local(on), move |_: bool| {
        editor.toggle_lane(track, flip);
    });
    let face = match face {
        Face::Letter(letter) => AnyView::new(view! { text {{letter}} }),
        Face::Icons(off, lit) => AnyView::new(view! {
            stack(class = "vt-swap") {
                box(class = "vt-swap__item", attr:data-shown = move || flag(!on())) {
                    Lucide(icon = off, size = IconSize::Sm)
                }
                box(class = "vt-swap__item", attr:data-shown = move || flag(on())) {
                    Lucide(icon = lit, size = IconSize::Sm)
                }
            }
        }),
    };
    view! {
        Toggle(
            pressed = pressed,
            size = ToggleSize::Sm,
            label = format!("{label} {}", track.code()),
            class = "vt-switch",
            class = class
        ) {
            {face}
        }
    }
}
