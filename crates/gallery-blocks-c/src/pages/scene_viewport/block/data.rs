use super::camera::Camera;
use super::model::{Kind, Object, World};

/// The scene's file, as the title bar names it.
pub const FILE: &str = "workshop_still.scene";

/// How many objects the shader has room for.
pub const SLOTS: usize = 4;

/// Material colours, in sRGB. `scene.wgsl` has the same sixteen as `PALETTE`.
pub const PALETTE: [(&str, u32); 16] = [
    ("Clay", 0xe8e4dc),
    ("Concrete", 0x9a9a96),
    ("Graphite", 0x3a3b3f),
    ("Brick", 0xb5523b),
    ("Terracotta", 0xd9774a),
    ("Amber", 0xf2a93b),
    ("Lemon", 0xe8d44d),
    ("Moss", 0x7a9a4a),
    ("Jade", 0x3f9e7f),
    ("Teal", 0x2f8f9d),
    ("Cobalt", 0x2f5fd0),
    ("Indigo", 0x4b4fb8),
    ("Violet", 0x8a5cc7),
    ("Rose", 0xd65a8a),
    ("Gold", 0xd4a24a),
    ("Copper", 0xc46e3e),
];

/// Sky colours, in sRGB. `scene.wgsl` has the same sixteen as `SKY`.
pub const SKY: [(&str, u32); 16] = [
    ("Noon", 0x5a8fd8),
    ("Azure", 0x7fb2ec),
    ("Haze", 0xb9d3ee),
    ("Pale", 0xdfe8f2),
    ("Overcast", 0xa9b0b8),
    ("Storm", 0x5d6670),
    ("Dusk", 0x574a8f),
    ("Blush", 0xe09a8a),
    ("Sunset", 0xf3b26b),
    ("Ember", 0xd9603b),
    ("Night", 0x141a2e),
    ("Twilight", 0x2b3558),
    ("Mint", 0xbfe3d6),
    ("Sand", 0xe9dcc0),
    ("Studio", 0x4a4d52),
    ("Softbox", 0xc9ccd1),
];

pub fn objects() -> Vec<Object> {
    vec![
        Object {
            id: 1,
            name: "Chrome Ball".to_owned(),
            kind: Kind::Sphere,
            location: [-1.55, 0.6, 0.35],
            rotation: [0.0, 0.0, 0.0],
            scale: 1.2,
            colour: 1,
            roughness: 0.1,
            metallic: 1.0,
            visible: true,
        },
        Object {
            id: 2,
            name: "Shipping Crate".to_owned(),
            kind: Kind::Cube,
            location: [0.45, 0.5, -0.9],
            rotation: [0.0, 24.0, 0.0],
            scale: 1.0,
            colour: 4,
            roughness: 0.7,
            metallic: 0.0,
            visible: true,
        },
        Object {
            id: 3,
            name: "Brass Ring".to_owned(),
            kind: Kind::Torus,
            location: [1.75, 0.22, 1.05],
            rotation: [0.0, 0.0, 0.0],
            scale: 1.6,
            colour: 14,
            roughness: 0.3,
            metallic: 1.0,
            visible: true,
        },
    ]
}

pub const WORLD: World = World {
    zenith: 0,
    horizon: 2,
    sun_azimuth: 135.0,
    sun_elevation: 42.0,
    ambient: 0.35,
};

pub const CAMERA: Camera = Camera {
    yaw: 34.0,
    pitch: 26.0,
    distance: 10.5,
    target: [0.15, 0.4, 0.25],
    ortho: false,
};

/// The name a new object of `kind` gets, as an editor numbers them: "Cube", then "Cube.001".
pub fn fresh_name(kind: Kind, taken: &[String]) -> String {
    let base = match kind {
        Kind::Sphere => "Sphere",
        other => other.label(),
    };
    if !taken.iter().any(|n| n == base) {
        return base.to_owned();
    }
    (1..)
        .map(|n| format!("{base}.{n:03}"))
        .find(|name| !taken.contains(name))
        .unwrap_or_else(|| base.to_owned())
}

/// `#rrggbb` for a palette entry.
pub fn hex(rgb: u32) -> String {
    format!("#{rgb:06x}")
}
