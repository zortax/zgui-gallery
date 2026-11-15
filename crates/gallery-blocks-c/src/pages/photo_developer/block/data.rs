//! The catalogue: twelve frames from a week in the Dolomites, with what the camera wrote down
//! about each and how the shoot was rated before developing started.

use super::marks::{ColorLabel, Flag, Marks};
use super::param::Param;

/// Where a photo's full-size preview and its filmstrip thumbnail live.
macro_rules! photo {
    ($name:literal) => {
        (
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/pages/photo_developer/photos/",
                $name,
                ".jpg"
            ),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/pages/photo_developer/photos/thumbs/",
                $name,
                ".jpg"
            ),
        )
    };
}

pub const CATALOGUE: &str = "Dolomites 2026";

/// The preview's own size, which is what 100% shows pixel for pixel.
pub const PREVIEW: (f64, f64) = (960.0, 640.0);

/// One hump of a photo's tonal distribution: where it sits on the 0–1 scale, how wide it is and
/// how much of the frame it accounts for. Three of them describe a scene well enough for the
/// histogram to move the way the real one would.
#[derive(Copy, Clone, Debug)]
pub struct Tone {
    pub at: f64,
    pub spread: f64,
    pub weight: f64,
}

const fn tone(at: f64, spread: f64, weight: f64) -> Tone {
    Tone { at, spread, weight }
}

pub struct Photo {
    pub file: &'static str,
    pub title: &'static str,
    pub image: &'static str,
    pub thumb: &'static str,
    pub camera: &'static str,
    pub lens: &'static str,
    pub focal: f64,
    pub iso: u32,
    /// Seconds, as the camera writes them: `1/250` or `20`.
    pub shutter: &'static str,
    pub aperture: f64,
    pub bias: f64,
    pub taken: &'static str,
    /// The white balance the camera chose, in kelvin and tint.
    pub kelvin: f64,
    pub tint: f64,
    pub tones: [Tone; 3],
    /// How far each of red, green and blue sits from the luminance, on average.
    pub cast: [f64; 3],
}

const XT5: &str = "FUJIFILM X-T5";
const ZOOM: &str = "XF16-55mmF2.8 R LM WR";
const TELE: &str = "XF70-300mmF4-5.6 R LM OIS WR";
const WIDE: &str = "XF16mmF1.4 R WR";

#[rustfmt::skip]
pub static PHOTOS: [Photo; 12] = [
    Photo {
        file: "DSCF4102.RAF", title: "Lago di Sorapis at dawn",
        image: photo!("sorapis").0, thumb: photo!("sorapis").1,
        camera: XT5, lens: ZOOM, focal: 18.0, iso: 160, shutter: "1/60", aperture: 8.0, bias: -0.3,
        taken: "2026-10-02 07:14", kelvin: 5200.0, tint: 6.0,
        tones: [tone(0.15, 0.04, 0.24), tone(0.35, 0.105, 0.42), tone(0.53, 0.155, 0.34)],
        cast: [0.010, -0.007, 0.039],
    },
    Photo {
        file: "DSCF4117.RAF", title: "Tre Cime, first light",
        image: photo!("tre-cime").0, thumb: photo!("tre-cime").1,
        camera: XT5, lens: ZOOM, focal: 33.0, iso: 125, shutter: "1/125", aperture: 11.0, bias: -0.7,
        taken: "2026-10-03 06:58", kelvin: 5600.0, tint: 4.0,
        tones: [tone(0.10, 0.05, 0.45), tone(0.26, 0.042, 0.25), tone(0.44, 0.18, 0.30)],
        cast: [0.044, -0.012, -0.006],
    },
    Photo {
        file: "DSCF4140.RAF", title: "Larches in the fog",
        image: photo!("larch-fog").0, thumb: photo!("larch-fog").1,
        camera: XT5, lens: TELE, focal: 142.0, iso: 400, shutter: "1/250", aperture: 5.6, bias: 0.7,
        taken: "2026-10-03 09:21", kelvin: 6100.0, tint: 2.0,
        tones: [tone(0.23, 0.04, 0.56), tone(0.67, 0.137, 0.22), tone(0.86, 0.066, 0.22)],
        cast: [0.045, -0.004, -0.098],
    },
    Photo {
        file: "DSCF4166.RAF", title: "Seceda ridgeline",
        image: photo!("seceda").0, thumb: photo!("seceda").1,
        camera: XT5, lens: ZOOM, focal: 16.0, iso: 125, shutter: "1/500", aperture: 8.0, bias: 0.0,
        taken: "2026-10-04 11:42", kelvin: 5450.0, tint: 3.0,
        tones: [tone(0.36, 0.067, 0.44), tone(0.52, 0.087, 0.45), tone(0.61, 0.14, 0.11)],
        cast: [-0.112, 0.033, -0.001],
    },
    Photo {
        file: "DSCF4189.RAF", title: "Passo Giau, blue hour",
        image: photo!("blue-hour").0, thumb: photo!("blue-hour").1,
        camera: XT5, lens: ZOOM, focal: 27.0, iso: 800, shutter: "4", aperture: 8.0, bias: 0.0,
        taken: "2026-10-04 19:12", kelvin: 4650.0, tint: 10.0,
        tones: [tone(0.07, 0.03, 0.37), tone(0.12, 0.03, 0.17), tone(0.21, 0.06, 0.47)],
        cast: [-0.040, 0.001, 0.106],
    },
    Photo {
        file: "DSCF4203.RAF", title: "Milky Way over the Cadini",
        image: photo!("milky-way").0, thumb: photo!("milky-way").1,
        camera: XT5, lens: WIDE, focal: 16.0, iso: 3200, shutter: "20", aperture: 1.4, bias: 0.0,
        taken: "2026-10-05 22:47", kelvin: 3900.0, tint: 12.0,
        tones: [tone(0.03, 0.03, 0.58), tone(0.07, 0.03, 0.23), tone(0.16, 0.066, 0.19)],
        cast: [-0.007, -0.001, 0.030],
    },
    Photo {
        file: "DSCF4231.RAF", title: "Val di Funes in October",
        image: photo!("val-di-funes").0, thumb: photo!("val-di-funes").1,
        camera: XT5, lens: TELE, focal: 88.0, iso: 160, shutter: "1/320", aperture: 8.0, bias: 0.0,
        taken: "2026-10-06 15:03", kelvin: 5800.0, tint: 5.0,
        tones: [tone(0.23, 0.04, 0.11), tone(0.34, 0.063, 0.38), tone(0.57, 0.088, 0.50)],
        cast: [-0.025, 0.010, -0.021],
    },
    Photo {
        file: "DSCF4258.RAF", title: "Marmolada glacier",
        image: photo!("marmolada").0, thumb: photo!("marmolada").1,
        camera: XT5, lens: ZOOM, focal: 41.0, iso: 125, shutter: "1/1000", aperture: 9.0, bias: 1.0,
        taken: "2026-10-07 12:26", kelvin: 6000.0, tint: -2.0,
        tones: [tone(0.58, 0.067, 0.37), tone(0.72, 0.095, 0.45), tone(0.93, 0.03, 0.19)],
        cast: [-0.056, 0.010, 0.065],
    },
    Photo {
        file: "DSCF4277.RAF", title: "Storm over Alpe di Siusi",
        image: photo!("storm").0, thumb: photo!("storm").1,
        camera: XT5, lens: ZOOM, focal: 24.0, iso: 200, shutter: "1/200", aperture: 8.0, bias: -0.3,
        taken: "2026-10-07 17:35", kelvin: 5100.0, tint: 8.0,
        tones: [tone(0.18, 0.038, 0.45), tone(0.26, 0.057, 0.20), tone(0.35, 0.086, 0.35)],
        cast: [-0.013, 0.007, -0.029],
    },
    Photo {
        file: "DSCF4290.RAF", title: "Lago di Braies at noon",
        image: photo!("braies").0, thumb: photo!("braies").1,
        camera: XT5, lens: ZOOM, focal: 20.0, iso: 125, shutter: "1/400", aperture: 8.0, bias: 0.0,
        taken: "2026-10-08 12:10", kelvin: 5500.0, tint: 4.0,
        tones: [tone(0.20, 0.03, 0.25), tone(0.43, 0.048, 0.30), tone(0.53, 0.099, 0.45)],
        cast: [-0.121, 0.028, 0.082],
    },
    Photo {
        file: "DSCF4312.RAF", title: "Forest stream, long exposure",
        image: photo!("stream").0, thumb: photo!("stream").1,
        camera: XT5, lens: ZOOM, focal: 35.0, iso: 125, shutter: "2", aperture: 16.0, bias: -1.0,
        taken: "2026-10-08 16:48", kelvin: 4900.0, tint: 6.0,
        tones: [tone(0.04, 0.03, 0.55), tone(0.09, 0.04, 0.25), tone(0.40, 0.094, 0.20)],
        cast: [-0.004, 0.002, -0.011],
    },
    Photo {
        file: "DSCF4335.RAF", title: "Sunset from Lagazuoi",
        image: photo!("lagazuoi").0, thumb: photo!("lagazuoi").1,
        camera: XT5, lens: TELE, focal: 210.0, iso: 200, shutter: "1/640", aperture: 8.0, bias: -0.7,
        taken: "2026-10-09 18:31", kelvin: 5700.0, tint: 7.0,
        tones: [tone(0.09, 0.047, 0.32), tone(0.29, 0.122, 0.45), tone(0.52, 0.19, 0.23)],
        cast: [0.151, -0.040, -0.048],
    },
];

/// How the shoot was culled before developing started.
pub fn marks() -> Vec<Marks> {
    use ColorLabel::{Blue, Green, Purple, Red, Yellow};
    let rows: [(u8, Option<ColorLabel>, Flag); 12] = [
        (4, Some(Green), Flag::Pick),
        (3, None, Flag::None),
        (2, Some(Yellow), Flag::None),
        (3, None, Flag::Pick),
        (1, Some(Blue), Flag::None),
        (5, Some(Purple), Flag::Pick),
        (2, None, Flag::None),
        (0, None, Flag::Reject),
        (3, Some(Red), Flag::None),
        (2, None, Flag::None),
        (0, Some(Blue), Flag::None),
        (4, Some(Green), Flag::Pick),
    ];
    rows.into_iter()
        .map(|(stars, label, flag)| Marks { stars, label, flag })
        .collect()
}

/// The steps already taken on a few of the photos, oldest first, so their history has
/// something in it when the catalogue opens.
pub fn earlier_steps(photo: usize) -> &'static [(Param, f64)] {
    match photo {
        0 => &[
            (Param::Temperature, 5650.0),
            (Param::Exposure, 0.35),
            (Param::Shadows, 24.0),
            (Param::Vibrance, 18.0),
        ],
        5 => &[
            (Param::Exposure, 1.15),
            (Param::Temperature, 3650.0),
            (Param::Clarity, 22.0),
            (Param::Dehaze, 16.0),
            (Param::NoiseReduction, 35.0),
        ],
        11 => &[
            (Param::Highlights, -42.0),
            (Param::Vibrance, 12.0),
            (Param::Vignette, -24.0),
        ],
        _ => &[],
    }
}
