use gallery_kit::icons::lucide;

/// The four primitives the shader can draw, in the order its `primitive` switch lists them.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Sphere,
    Cube,
    Torus,
    Cylinder,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Sphere, Kind::Cube, Kind::Torus, Kind::Cylinder];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Sphere => "UV Sphere",
            Kind::Cube => "Cube",
            Kind::Torus => "Torus",
            Kind::Cylinder => "Cylinder",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Kind::Sphere => lucide::GLOBE,
            Kind::Cube => lucide::BOX,
            Kind::Torus => lucide::TORUS,
            Kind::Cylinder => lucide::CYLINDER,
        }
    }

    /// The code the shader switches on.
    pub fn code(self) -> u32 {
        self as u32
    }

    /// Half the object's height at scale one, so a new object rests on the floor.
    pub fn rest(self) -> f64 {
        match self {
            Kind::Torus => 0.14,
            _ => 0.5,
        }
    }
}

/// One object of the scene. Values are kept at the steps the properties panel shows; the shader
/// stores positions, scale and material at those steps or finer, and angles in 256ths of a turn,
/// which picking reads back the same way.
#[derive(Clone, PartialEq, Debug)]
pub struct Object {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    /// Metres, Y up.
    pub location: [f64; 3],
    /// Degrees about X, then Y, then Z.
    pub rotation: [f64; 3],
    pub scale: f64,
    /// An index into `data::PALETTE`.
    pub colour: usize,
    pub roughness: f64,
    pub metallic: f64,
    pub visible: bool,
}

/// The sky and the sun.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct World {
    /// Indices into `data::SKY`.
    pub zenith: usize,
    pub horizon: usize,
    /// Degrees from +Z toward +X.
    pub sun_azimuth: f64,
    /// Degrees above the horizon.
    pub sun_elevation: f64,
    pub ambient: f64,
}

/// How the viewport shades, as the header's toggles name them.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Shading {
    Solid,
    Material,
    Normals,
    Wire,
}

impl Shading {
    pub const ALL: [Shading; 4] = [
        Shading::Solid,
        Shading::Material,
        Shading::Normals,
        Shading::Wire,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Shading::Solid => "solid",
            Shading::Material => "material",
            Shading::Normals => "normals",
            Shading::Wire => "wire",
        }
    }

    pub fn from_key(key: &str) -> Option<Shading> {
        Shading::ALL.into_iter().find(|s| s.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Shading::Solid => "Solid",
            Shading::Material => "Material preview",
            Shading::Normals => "Normals",
            Shading::Wire => "Wireframe",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Shading::Solid => lucide::CIRCLE,
            Shading::Material => lucide::SPARKLES,
            Shading::Normals => lucide::ORBIT,
            Shading::Wire => lucide::GRID_3X3,
        }
    }

    pub fn code(self) -> u32 {
        self as u32
    }
}

/// What the outliner and the properties panel are showing.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Pick {
    Nothing,
    Camera,
    Sun,
    Object(u32),
}
