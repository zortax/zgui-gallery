use zgui::prelude::*;

use super::camera::{Camera, View};
use super::editor::Editor;
use super::model::Object;

/// The centre and radius of a sphere around `objects`, each counted as a ball as wide as it is.
fn bounds<'a>(objects: impl Iterator<Item = &'a Object>) -> Option<([f64; 3], f64)> {
    let balls: Vec<([f64; 3], f64)> = objects.map(|o| (o.location, 0.75 * o.scale)).collect();
    let first = balls.first()?;
    let (mut low, mut high) = (first.0, first.0);
    for (c, r) in &balls {
        for i in 0..3 {
            low[i] = low[i].min(c[i] - r);
            high[i] = high[i].max(c[i] + r);
        }
    }
    let centre = [
        (low[0] + high[0]) / 2.0,
        (low[1] + high[1]) / 2.0,
        (low[2] + high[2]) / 2.0,
    ];
    let radius = balls
        .iter()
        .map(|(c, r)| {
            let d = [c[0] - centre[0], c[1] - centre[1], c[2] - centre[2]];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() + r
        })
        .fold(0.5, f64::max);
    Some((centre, radius))
}

impl Editor {
    /// 1, 3 and 7 on the number pad, and with Ctrl the views opposite.
    pub fn view(self, view: View) {
        let camera = self.camera.get_untracked();
        self.fly_to(camera.facing(view));
    }

    /// 5 on the number pad.
    pub fn toggle_ortho(self) {
        let camera = self.camera.get_untracked();
        self.set_camera(Camera {
            ortho: !camera.ortho,
            ..camera
        });
    }

    /// Home: every visible object in view.
    pub fn frame_all(self) {
        let fit = self
            .objects
            .with_untracked(|all| bounds(all.iter().filter(|o| o.visible)));
        let camera = self.camera.get_untracked();
        let to = match fit {
            Some((centre, radius)) => camera.framing(centre, radius),
            None => camera.framing([0.0, 0.0, 0.0], 3.0),
        };
        self.fly_to(to);
    }

    /// F, or a double-click in the outliner: the selected object in view.
    pub fn frame_selected(self) {
        let Some(id) = self.selected_id_untracked() else {
            self.frame_all();
            return;
        };
        let Some(object) = self.object_untracked(id) else {
            return;
        };
        if let Some((centre, radius)) = bounds(std::iter::once(&object)) {
            let camera = self.camera.get_untracked();
            self.fly_to(camera.framing(centre, radius.max(1.0)));
        }
    }

    /// The wheel: each notch eases the camera a step closer or further.
    pub fn zoom(self, notches: f64) {
        // Notches that come faster than the flight add up rather than restarting from midway.
        self.fly_to(self.destination().zoom(notches));
    }
}
