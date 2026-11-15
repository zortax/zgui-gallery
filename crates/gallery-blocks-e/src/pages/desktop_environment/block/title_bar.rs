use zgui::prelude::*;
use zgui::{component, view};

use super::apps::App;
use super::desktop::Desktop;
use super::geometry::Rect;
use super::window_buttons::WindowButtonsProps;

/// How far the pointer travels before a press on the title bar becomes a move, in CSS pixels.
const DRAG_START: f32 = 4.0;

/// A press on the title bar that may become a move.
#[derive(Copy, Clone)]
struct Grab {
    from: (f32, f32),
    start: Rect,
    moving: bool,
}

/// The title bar: the window's buttons and its title. Dragging it moves the window; dragging
/// to the screen's left or right edge offers that half, to the top the whole screen, and
/// letting go there tiles the window. A double-click maximizes it or puts it back.
///
/// Once the press has travelled far enough to be a move, the bar captures the pointer, so
/// the window follows however fast the pointer goes, and lets it go on release.
#[component]
pub fn TitleBar(desktop: Desktop, app: App) -> impl IntoView {
    let window = desktop.window(app);
    let grab = StoredValue::new_local(None::<Grab>);

    view! {
        row(
            class = "de-win__bar",
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    let from = desktop.local(ev.position);
                    grab.set_value(Some(Grab { from, start: window.free.get_untracked(), moving: false }));
                }
            },
            on:pointer_move = move |ev| {
                let Some(mut g) = grab.get_value() else { return };
                let at = desktop.local(ev.position);
                let (dx, dy) = (at.0 - g.from.0, at.1 - g.from.1);
                if !g.moving {
                    if dx.abs() + dy.abs() < DRAG_START {
                        return;
                    }
                    ev.capture_pointer();
                    g.start = window.loosen(desktop.size(), g.from.0);
                    g.moving = true;
                    grab.set_value(Some(g));
                }
                window.move_by(g.start, dx, dy, desktop.size());
                desktop.snap.set(desktop.snap_at(at));
            },
            on:pointer_up = move |ev| {
                if grab.get_value().is_some_and(|g| g.moving) {
                    ev.release_pointer();
                    desktop.drop_window(app);
                }
                grab.set_value(None);
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                grab.set_value(None);
                desktop.snap.set(None);
            },
            on:double_click = move |_| desktop.toggle_maximize(app)
        ) {
            WindowButtons(desktop = desktop, app = app)
            box(class = "de-win__title") { text {{move || window.title.get()}} }
        }
    }
}
