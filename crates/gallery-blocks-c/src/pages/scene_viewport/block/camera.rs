/// The viewport's camera: it orbits a target point at a distance, as in every 3D editor.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Camera {
    /// Degrees about the vertical, from +Z toward +X.
    pub yaw: f64,
    /// Degrees above the ground plane.
    pub pitch: f64,
    /// Metres from the target.
    pub distance: f64,
    pub target: [f64; 3],
    pub ortho: bool,
}

/// Half the tangent of the vertical field of view. `scene.wgsl` uses the same.
pub const HALF_FOV_TAN: f64 = 0.36397;
/// How far behind the target an orthographic view casts its rays from. `scene.wgsl` uses the
/// same.
pub const ORTHO_BACK: f64 = 40.0;
pub const MIN_DISTANCE: f64 = 1.0;
pub const MAX_DISTANCE: f64 = 60.0;

/// The fixed views the number keys go to.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum View {
    Front,
    Back,
    Right,
    Left,
    Top,
    Bottom,
}

impl View {
    /// Yaw and pitch, in degrees.
    pub fn angles(self) -> (f64, f64) {
        match self {
            View::Front => (0.0, 0.0),
            View::Back => (180.0, 0.0),
            View::Right => (90.0, 0.0),
            View::Left => (-90.0, 0.0),
            View::Top => (0.0, 90.0),
            View::Bottom => (0.0, -90.0),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            View::Front => "Front",
            View::Back => "Back",
            View::Right => "Right",
            View::Left => "Left",
            View::Top => "Top",
            View::Bottom => "Bottom",
        }
    }
}

type Vec3 = [f64; 3];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn scaled(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn normalized(a: Vec3) -> Vec3 {
    scaled(a, 1.0 / dot(a, a).sqrt().max(1e-9))
}

/// Puts an angle in degrees into −180..180.
pub fn wrap_degrees(a: f64) -> f64 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}

impl Camera {
    /// From the target toward the eye, as a unit vector.
    pub fn back(self) -> Vec3 {
        let (y, p) = (self.yaw.to_radians(), self.pitch.to_radians());
        [p.cos() * y.sin(), p.sin(), p.cos() * y.cos()]
    }

    /// The screen's right and up, in the world.
    pub fn axes(self) -> (Vec3, Vec3) {
        let y = self.yaw.to_radians();
        let right = [y.cos(), 0.0, -y.sin()];
        let f = scaled(self.back(), -1.0);
        let up = [
            right[1] * f[2] - right[2] * f[1],
            right[2] * f[0] - right[0] * f[2],
            right[0] * f[1] - right[1] * f[0],
        ];
        (right, up)
    }

    pub fn eye(self) -> Vec3 {
        add(self.target, scaled(self.back(), self.distance))
    }

    /// The ray through a point of the viewport, given in −aspect..aspect by −1..1 with +y up,
    /// as `scene.wgsl` casts it.
    pub fn ray(self, ndc: (f64, f64)) -> (Vec3, Vec3) {
        let (right, up) = self.axes();
        let forward = scaled(self.back(), -1.0);
        let across = add(scaled(right, ndc.0), scaled(up, ndc.1));
        if self.ortho {
            let half = self.distance * HALF_FOV_TAN;
            let behind = add(self.target, scaled(forward, -ORTHO_BACK));
            (add(behind, scaled(across, half)), forward)
        } else {
            let dir = normalized(add(forward, scaled(across, HALF_FOV_TAN)));
            (self.eye(), dir)
        }
    }

    /// Turns the camera about its target by a drag of `dx`, `dy` CSS pixels.
    pub fn orbit(self, dx: f64, dy: f64) -> Camera {
        Camera {
            yaw: wrap_degrees(self.yaw - dx * 0.4),
            pitch: (self.pitch + dy * 0.4).clamp(-90.0, 90.0),
            ..self
        }
    }

    /// Slides the target with the screen so the point under the pointer stays under it.
    /// `height` is the viewport's height in CSS pixels.
    pub fn pan(self, dx: f64, dy: f64, height: f64) -> Camera {
        let (right, up) = self.axes();
        let per_px = 2.0 * self.distance * HALF_FOV_TAN / height.max(1.0);
        let moved = add(scaled(right, -dx * per_px), scaled(up, dy * per_px));
        Camera {
            target: clamp_target(add(self.target, moved)),
            ..self
        }
    }

    /// Moves in or out by wheel notches; positive is toward the target.
    pub fn zoom(self, notches: f64) -> Camera {
        Camera {
            distance: (self.distance * 0.88f64.powf(notches)).clamp(MIN_DISTANCE, MAX_DISTANCE),
            ..self
        }
    }

    pub fn facing(self, view: View) -> Camera {
        let (yaw, pitch) = view.angles();
        Camera { yaw, pitch, ..self }
    }

    /// Fits a sphere at `centre` of `radius` in view.
    pub fn framing(self, centre: Vec3, radius: f64) -> Camera {
        let distance =
            (radius * 1.25 / HALF_FOV_TAN.atan().sin()).clamp(MIN_DISTANCE, MAX_DISTANCE);
        Camera {
            target: clamp_target(centre),
            distance,
            ..self
        }
    }

    /// The straight-line blend toward `to`, the short way round in yaw.
    pub fn toward(self, to: Camera, k: f64) -> Camera {
        let lerp = |a: f64, b: f64| a + (b - a) * k;
        let turn = wrap_degrees(to.yaw - self.yaw);
        Camera {
            yaw: wrap_degrees(self.yaw + turn * k),
            pitch: lerp(self.pitch, to.pitch),
            distance: (self.distance.ln() + (to.distance.ln() - self.distance.ln()) * k).exp(),
            target: [
                lerp(self.target[0], to.target[0]),
                lerp(self.target[1], to.target[1]),
                lerp(self.target[2], to.target[2]),
            ],
            ortho: to.ortho,
        }
    }

    /// Which fixed view this is, if it is one.
    pub fn aligned(self) -> Option<View> {
        [
            View::Front,
            View::Back,
            View::Right,
            View::Left,
            View::Top,
            View::Bottom,
        ]
        .into_iter()
        .find(|v| {
            let (yaw, pitch) = v.angles();
            let pole = pitch.abs() == 90.0 && (self.pitch - pitch).abs() < 0.05;
            pole || (wrap_degrees(self.yaw - yaw).abs() < 0.05 && (self.pitch - pitch).abs() < 0.05)
        })
    }
}

/// The target stays where the shader can store it.
fn clamp_target(t: Vec3) -> Vec3 {
    [
        t[0].clamp(-16.0, 16.0),
        t[1].clamp(-4.0, 12.0),
        t[2].clamp(-16.0, 16.0),
    ]
}
