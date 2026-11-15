//! The viewport's shader and the block it is drawn with.
//!
//! A paint effect's parameters are one block of at most 64 bytes, compared field by field with
//! the WGSL `Params` when the effect is registered. A whole scene — a camera, four objects with
//! transforms and materials, a sky and a sun — fits when it is packed into sixteen words, each
//! quantity stored as a fraction of a fixed range in a fixed number of bits.

use zgui::prelude::*;

use super::camera::Camera;
use super::model::{Object, Shading, World};

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, ShaderParams)]
pub struct SceneParams {
    /// The orbit's angles, the point it turns about, the flags with that point's height and the
    /// orbit's distance, and the world.
    pub view: [u32; 4],
    /// One word per object slot in each: where it stands on the floor plan...
    pub place: [u32; 4],
    /// ...its height, scale, roughness and metallic...
    pub form: [u32; 4],
    /// ...and its rotation, colour, kind and visibility.
    pub look: [u32; 4],
}

pub static SCENE: ShaderEffect<SceneParams> = shader! {
    name: "scene-viewport",
    mode: Paint,
    params: SceneParams,
    path: "src/pages/scene_viewport/block/scene.wgsl",
};

/// Everything the shader draws, in the editor's own units.
pub struct Frame<'a> {
    pub camera: Camera,
    pub objects: &'a [Object],
    pub world: World,
    pub shading: Shading,
    /// The slot of the selected object.
    pub selected: Option<usize>,
    pub overlays: bool,
}

/// `value` within `low..high`, as a whole number of `bits` bits.
fn ranged(value: f64, low: f64, high: f64, bits: u32) -> u32 {
    let top = f64::from((1u32 << bits) - 1);
    (((value - low) / (high - low)).clamp(0.0, 1.0) * top).round() as u32
}

/// An angle in degrees, as a count of `1 / 2^bits` turns.
fn turn(degrees: f64, bits: u32) -> u32 {
    let steps = f64::from(1u32 << bits);
    ((degrees / 360.0).rem_euclid(1.0) * steps).round() as u32 % (1 << bits)
}

/// A value kept in steps of `step`, as a count of steps.
fn steps(value: f64, step: f64, bits: u32) -> u32 {
    ((value / step).round().max(0.0) as u32).min((1 << bits) - 1)
}

/// A point on the floor plan, X and Z in 16 bits each: where an object stands, or the point
/// the camera orbits.
fn floor_plan(x: f64, z: f64) -> u32 {
    ranged(x, -16.0, 16.0, 16) | ranged(z, -16.0, 16.0, 16) << 16
}

/// An object's rotation about one axis as the shader draws it: in 256ths of a turn. Picking
/// turns objects by the same angles, so it finds what is drawn.
pub fn drawn_angle(degrees: f64) -> f64 {
    f64::from(turn(degrees, 8)) * 360.0 / 256.0
}

fn object_words(o: &Object) -> [u32; 3] {
    let [x, y, z] = o.location;
    let [rx, ry, rz] = o.rotation;
    [
        floor_plan(x, z),
        ranged(y, -4.0, 12.0, 12)
            | steps(o.scale, 0.05, 8) << 12
            | steps(o.roughness, 0.05, 5) << 20
            | steps(o.metallic, 0.05, 5) << 25,
        turn(rx, 8)
            | turn(ry, 8) << 8
            | turn(rz, 8) << 16
            | (o.colour as u32 & 15) << 24
            | o.kind.code() << 28
            | u32::from(o.visible) << 30,
    ]
}

pub fn pack(frame: &Frame<'_>) -> SceneParams {
    let c = frame.camera;
    let orbit = turn(c.yaw, 16) | ranged(c.pitch, -90.0, 90.0, 16) << 16;
    let target = floor_plan(c.target[0], c.target[2]);
    let selected = frame.selected.map_or(0, |slot| slot as u32 + 1);
    let lens = frame.shading.code()
        | selected << 2
        | u32::from(frame.overlays) << 5
        | u32::from(c.ortho) << 6
        | ranged(c.target[1], -4.0, 12.0, 12) << 7
        // The distance is stored on a log scale, from half a metre to 64 m.
        | ranged((c.distance / 0.5).log2(), 0.0, 7.0, 13) << 19;
    let w = frame.world;
    let world = (w.zenith as u32 & 15)
        | (w.horizon as u32 & 15) << 4
        | turn(w.sun_azimuth, 8) << 8
        | ranged(w.sun_elevation, 0.0, 90.0, 7) << 16
        | steps(w.ambient, 0.05, 5) << 23;

    let mut params = SceneParams {
        view: [orbit, target, lens, world],
        ..SceneParams::default()
    };
    // An empty slot stays zero, which the shader reads as hidden.
    for (slot, o) in frame.objects.iter().take(4).enumerate() {
        [params.place[slot], params.form[slot], params.look[slot]] = object_words(o);
    }
    params
}
