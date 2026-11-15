//! What the pointer, the wheel and the keys do on the tracks.

use zgui::prelude::*;

use super::geometry::Window;
use super::pointer::{Local, local};
use super::session::Session;

/// How far a press has to travel before it is a pan rather than a click.
const SLOP: f64 = 3.0;
/// How much one notch of the wheel zooms.
const NOTCH: f64 = 1.25;

/// A press on the tracks: where it started and what the view was then.
#[derive(Clone, Copy)]
struct Press {
    x: f64,
    view: Window,
    panning: bool,
}

#[derive(Clone, Copy)]
pub struct Gesture {
    session: Session,
    press: StoredValue<Option<Press>, LocalStorage>,
}

impl Gesture {
    pub fn new(session: Session) -> Self {
        Self {
            session,
            press: StoredValue::new_local(None),
        }
    }

    fn at(self, x: f32, y: f32) -> Option<Local> {
        local(self.session.tracks, x, y)
    }

    pub fn down(self, ev: &mut EventCx<'_, events::PointerDown>) {
        if ev.button != Some(PointerButton::Primary) {
            return;
        }
        let Some(at) = self.at(ev.position.x.0, ev.position.y.0) else {
            return;
        };
        ev.capture_pointer();
        self.press.set_value(Some(Press {
            x: at.x,
            view: self.session.view.get_untracked(),
            panning: false,
        }));
    }

    pub fn moved(self, ev: &mut EventCx<'_, events::PointerMove>) {
        let Some(at) = self.at(ev.position.x.0, ev.position.y.0) else {
            return;
        };
        let Some(mut press) = self.press.get_value() else {
            self.session.hover_at(at.x, at.y);
            return;
        };
        let dx = at.x - press.x;
        if !press.panning && dx.abs() > SLOP {
            press.panning = true;
            self.press.set_value(Some(press));
            self.session.unhover();
        }
        if press.panning {
            self.session.pan_from(press.view, dx, at.width);
        }
    }

    /// A press that never moved is a click: it selects the span under it, or clears the
    /// selection over empty track.
    pub fn up(self, ev: &mut EventCx<'_, events::PointerUp>) {
        ev.release_pointer();
        let Some(press) = self.press.get_value() else {
            return;
        };
        self.press.set_value(None);
        let Some(at) = self.at(ev.position.x.0, ev.position.y.0) else {
            return;
        };
        if !press.panning {
            self.session.select(self.session.span_at(at.x, at.y));
        }
        self.session.hover_at(at.x, at.y);
    }

    pub fn left(self) {
        if self.press.get_value().is_none() {
            self.session.unhover();
        }
    }

    pub fn double(self, ev: &mut EventCx<'_, events::DoubleClick>) {
        let Some(at) = self.at(ev.position.x.0, ev.position.y.0) else {
            return;
        };
        if let Some(id) = self.session.span_at(at.x, at.y) {
            self.session.zoom_to_span(id);
        }
    }

    /// The wheel zooms around the pointer; a sideways scroll, or Shift with the wheel, pans.
    pub fn wheel(self, ev: &mut EventCx<'_, events::Wheel>) {
        let Some(at) = self.at(ev.position.x.0, ev.position.y.0) else {
            return;
        };
        let (dx, dy) = match ev.delta {
            ScrollDelta::Lines { x, y } => (f64::from(x) * 40.0, f64::from(y) * 40.0),
            ScrollDelta::Pixels(size) => (f64::from(size.width.0), f64::from(size.height.0)),
            _ => (0.0, 0.0),
        };
        let (dx, dy) = if ev.modifiers.shift() {
            (dy, 0.0)
        } else {
            (dx, dy)
        };
        let view = self.session.view.get_untracked();
        if dx != 0.0 {
            self.session.pan_from(view, -dx, at.width);
        }
        if dy != 0.0 {
            let factor = NOTCH.powf(dy / 40.0);
            self.session.zoom_at(view.t(at.x, at.width), factor);
        }
        self.session.hover_at(at.x, at.y);
        ev.prevent_default();
        ev.stop_propagation();
    }

    pub fn key(self, ev: &mut EventCx<'_, events::KeyDown>) {
        let session = self.session;
        let view = session.view.get_untracked();
        let step = view.len() * 0.2;
        let shift = |by: f64| Window {
            start: view.start + by,
            end: view.end + by,
        };
        match &ev.key {
            Key::Named(NamedKey::ArrowLeft) => session.glide_to(shift(-step)),
            Key::Named(NamedKey::ArrowRight) => session.glide_to(shift(step)),
            Key::Named(NamedKey::ArrowUp) => session.zoom(0.5),
            Key::Named(NamedKey::ArrowDown) => session.zoom(2.0),
            Key::Named(NamedKey::Home) => session.fit(),
            Key::Named(NamedKey::Escape) => session.select(None),
            key => match key.as_str() {
                Some("w" | "W" | "+" | "=") => session.zoom(0.5),
                Some("s" | "S" | "-") => session.zoom(2.0),
                Some("a" | "A") => session.glide_to(shift(-step)),
                Some("d" | "D") => session.glide_to(shift(step)),
                Some("[") => session.step_slow(false),
                Some("]") => session.step_slow(true),
                _ => return,
            },
        }
        ev.prevent_default();
    }
}
