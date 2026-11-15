//! The viewport's frame loop: a `request_frame` callback that re-requests itself while the
//! camera is flying to a view or a drag is under way, counts the frames it gets for the stats
//! overlay, and stops asking when nothing moves.

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::camera::Camera;
use super::editor::Editor;

/// How long a flight to a new view takes, in seconds.
const FLIGHT: f64 = 0.32;

/// The camera on its way from one view to another.
#[derive(Copy, Clone, Debug)]
pub struct Flight {
    from: Camera,
    to: Camera,
    /// When the first frame of it was drawn.
    start: Option<Timestamp>,
}

/// The frame rate, smoothed over the last few frames.
#[derive(Copy, Clone, Default, Debug)]
pub struct Meter {
    last: Option<Timestamp>,
    rate: Option<f64>,
}

impl Editor {
    /// Moves the camera at once, as a drag does. A flight under way gives up.
    pub fn set_camera(self, camera: Camera) {
        self.flight.set_value(None);
        Editor::put(self.camera, camera);
    }

    /// Eases the camera to `to` over a third of a second.
    pub fn fly_to(self, to: Camera) {
        let from = self.camera.get_untracked();
        if from == to {
            return;
        }
        self.flight.set_value(Some(Flight {
            from,
            to,
            start: None,
        }));
        self.wake();
    }

    /// Where the camera is going: the end of the flight under way, or where it is.
    pub fn destination(self) -> Camera {
        self.flight
            .with_value(|f| f.map(|f| f.to))
            .unwrap_or_else(|| self.camera.get_untracked())
    }

    /// Starts the frame loop if it is not running.
    pub fn wake(self) {
        if self.frame.with_value(Option::is_none) {
            self.tick();
        }
    }

    fn busy(self) -> bool {
        self.drag.get_untracked().is_some() || self.flight.with_value(Option::is_some)
    }

    fn tick(self) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let handle = timers.request_frame(move |now| {
            self.count(now);
            self.advance(now);
            if self.busy() {
                self.tick();
            } else {
                // Not re-requesting is what stops the loop.
                self.frame.set_value(None);
                self.meter.set_value(Meter::default());
                Editor::put(self.fps, None);
            }
        });
        self.frame.set_value(Some(handle));
    }

    fn count(self, now: Timestamp) {
        let mut meter = self.meter.get_value();
        if let Some(last) = meter.last {
            let dt = now.saturating_since(last).as_secs_f64();
            if dt > 0.0 {
                let rate = (1.0 / dt).min(240.0);
                meter.rate = Some(meter.rate.map_or(rate, |r| r * 0.85 + rate * 0.15));
            }
        }
        meter.last = Some(now);
        self.meter.set_value(meter);
        // Shown to one decimal, so it is written only when that changes.
        let shown = meter.rate.map(|r| (r * 10.0).round() / 10.0);
        Editor::put(self.fps, shown);
    }

    fn advance(self, now: Timestamp) {
        let Some(mut flight) = self.flight.get_value() else {
            return;
        };
        let start = *flight.start.get_or_insert(now);
        let k = (now.saturating_since(start).as_secs_f64() / FLIGHT).min(1.0);
        let eased = 1.0 - (1.0 - k).powi(3);
        let camera = if k < 1.0 {
            flight.from.toward(flight.to, eased)
        } else {
            flight.to
        };
        Editor::put(self.camera, camera);
        self.flight.set_value((k < 1.0).then_some(flight));
    }
}
