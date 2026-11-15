//! Which object is under the pointer: the shader's own ray, cast again on the CPU against the
//! same distance functions, since a shader cannot answer a question.

use super::camera::{Camera, add, dot, scaled};
use super::model::{Kind, Object};
use super::shader::drawn_angle;

/// The distance from `p` to a primitive about a unit across, as `scene.wgsl` has it.
fn primitive(kind: Kind, p: [f64; 3]) -> f64 {
    let length = |v: [f64; 3]| dot(v, v).sqrt();
    match kind {
        Kind::Sphere => length(p) - 0.5,
        Kind::Cube => {
            let q = p.map(|c| c.abs() - 0.46);
            let outside = length(q.map(|c| c.max(0.0)));
            outside + q[0].max(q[1]).max(q[2]).min(0.0) - 0.04
        }
        Kind::Torus => {
            let ring = p[0].hypot(p[2]) - 0.38;
            ring.hypot(p[1]) - 0.14
        }
        Kind::Cylinder => {
            let d = [p[0].hypot(p[2]) - 0.36, p[1].abs() - 0.46];
            d[0].max(d[1]).min(0.0) + d[0].max(0.0).hypot(d[1].max(0.0)) - 0.04
        }
    }
}

/// `p` taken into the object's own frame: moved, unrotated Z, Y, X by the angles the shader
/// draws, and unscaled.
fn local(o: &Object, p: [f64; 3]) -> [f64; 3] {
    let mut q = [
        p[0] - o.location[0],
        p[1] - o.location[1],
        p[2] - o.location[2],
    ];
    let [rx, ry, rz] = o.rotation.map(|a| drawn_angle(a).to_radians());
    let (s, c) = (-rz).sin_cos();
    q = [c * q[0] - s * q[1], s * q[0] + c * q[1], q[2]];
    let (s, c) = (-ry).sin_cos();
    q = [c * q[0] + s * q[2], q[1], -s * q[0] + c * q[2]];
    let (s, c) = (-rx).sin_cos();
    q = [q[0], c * q[1] - s * q[2], s * q[1] + c * q[2]];
    scaled(q, 1.0 / o.scale.max(0.05))
}

/// The object a ray through `ndc` meets first, if it meets one before the floor.
pub fn object_at(camera: Camera, objects: &[Object], ndc: (f64, f64)) -> Option<u32> {
    let (origin, dir) = camera.ray(ndc);
    // Seen from above, the floor hides what is under it: the ray ends where it meets the floor.
    let floor = if origin[1] > 0.0 && dir[1] < 0.0 {
        -origin[1] / dir[1]
    } else {
        f64::MAX
    };
    let end = floor.min(80.0);
    let mut t = 0.0;
    for _ in 0..160 {
        let p = add(origin, scaled(dir, t));
        let (d, id) = objects
            .iter()
            .filter(|o| o.visible)
            .map(|o| (primitive(o.kind, local(o, p)) * o.scale, o.id))
            .fold((f64::MAX, None), |best, (d, id)| {
                if d < best.0 { (d, Some(id)) } else { best }
            });
        if d < 0.002 {
            return id;
        }
        t += d;
        if t > end {
            return None;
        }
    }
    None
}
