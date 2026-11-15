//! The window's own frame: rounded corners, a border and eight resize grips.

use zgui::prelude::*;
use zgui::{component, view};

/// The window outline. Its children are the rows of the window.
#[component]
pub(crate) fn Frame(children: Children) -> impl IntoView {
    let window = use_window();
    let flush = {
        let window = window.clone();
        move || {
            (window.maximized().get() || window.fullscreen().get().is_some())
                .then(|| "true".to_owned())
        }
    };

    view! {
        column(class = "frame", attr:data-flush = flush) {
            {children.into_view_once()}
            box(class = "frame__edges") {
                Grip(edge = ResizeEdge::North, class = "frame__edge frame__edge--n")
                Grip(edge = ResizeEdge::South, class = "frame__edge frame__edge--s")
                Grip(edge = ResizeEdge::West, class = "frame__edge frame__edge--w")
                Grip(edge = ResizeEdge::East, class = "frame__edge frame__edge--e")
                Grip(edge = ResizeEdge::NorthWest, class = "frame__edge frame__edge--nw")
                Grip(edge = ResizeEdge::NorthEast, class = "frame__edge frame__edge--ne")
                Grip(edge = ResizeEdge::SouthWest, class = "frame__edge frame__edge--sw")
                Grip(edge = ResizeEdge::SouthEast, class = "frame__edge frame__edge--se")
            }
        }
    }
}

/// One edge or corner the window resizes from.
#[component]
fn Grip(edge: ResizeEdge, class: &'static str) -> impl IntoView {
    let window = use_window();
    let cursor = match edge {
        ResizeEdge::North | ResizeEdge::South => CursorStyle::ResizeNorthSouth,
        ResizeEdge::East | ResizeEdge::West => CursorStyle::ResizeEastWest,
        ResizeEdge::NorthWest | ResizeEdge::SouthEast => CursorStyle::ResizeNorthWestSouthEast,
        _ => CursorStyle::ResizeNorthEastSouthWest,
    };
    let framed = {
        let window = window.clone();
        move || !window.maximized().get() && window.fullscreen().get().is_none()
    };

    view! {
        Show(when = framed) {
            box(
                class = class,
                on:pointer_down = window.resize_drag_handler(edge),
                on:pointer_enter = {
                    let window = window.clone();
                    move |_| window.set_cursor(cursor)
                },
                on:pointer_leave = {
                    let window = window.clone();
                    move |_| window.set_cursor(CursorStyle::Default)
                }
            ) {}
        }
    }
}
