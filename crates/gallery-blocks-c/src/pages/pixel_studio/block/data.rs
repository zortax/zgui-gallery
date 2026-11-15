//! The sprite the editor opens with: a 32 × 32 wanderer on a four-frame walk cycle, drawn on
//! four layers in the Endesga 32 palette.

use super::rgb::Rgb;
use super::sprite::{CLEAR, Cel, Layer, SIZE, Sprite, empty_cel, index};

pub const FILE: &str = "wanderer_walk.ase";

/// Endesga 32, by Endesga: a palette made for pixel art, with warm skin ramps and deep shadows.
pub const ENDESGA_32: [u32; 32] = [
    0xbe4a2f, 0xd77643, 0xead4aa, 0xe4a672, 0xb86f50, 0x733e39, 0x3e2731, 0xa22633, //
    0xe43b44, 0xf77622, 0xfeae34, 0xfee761, 0x63c74d, 0x3e8948, 0x265c42, 0x193c3e, //
    0x124e89, 0x0099db, 0x2ce8f5, 0xffffff, 0xc0cbdc, 0x8b9bb4, 0x5a6988, 0x3a4466, //
    0x262b44, 0x181425, 0xff0044, 0x68386c, 0xb55088, 0xf6757a, 0xe8b796, 0xc28569,
];

pub const PALETTE_NAME: &str = "Endesga 32";

/// The art below writes each palette index as a letter.
fn ink(letter: char) -> u8 {
    match letter {
        'h' => 0,  // hair
        'H' => 1,  // hair, lit
        's' => 3,  // skin
        'S' => 4,  // skin, shaded
        'b' => 5,  // belt
        'o' => 6,  // boots
        'R' => 7,  // scarf, shaded
        'r' => 8,  // scarf
        'y' => 10, // buckle
        'T' => 16, // tunic, shaded
        't' => 17, // tunic
        'p' => 22, // trousers
        'P' => 23, // trousers, far leg
        'e' => 24, // eye
        _ => CLEAR,
    }
}

const OUTLINE: u8 = 25;
const GRASS: u8 = 12;
const GRASS_DARK: u8 = 13;
const DIRT: u8 = 5;
const SHADOW: u8 = 14;
const DUST: u8 = 20;
const DUST_FAINT: u8 = 21;

const HEAD: [&str; 10] = [
    "...hhhhhh...",
    "..hHHHHHhh..",
    ".hHhhhhhhhh.",
    ".hhhhhhhhhhh",
    "hhhhhhhhhssh",
    "hhhhhhhsssss",
    "hhhhhhssseSs",
    ".hhhhsssseSs",
    ".hhhSssssss.",
    "..hhSSSSSS..",
];

const TORSO: [&str; 7] = [
    "..rrrrrr", "..TttttT", "..Tttttt", "..Tttttt", "..Tttttt", "..bbbbyb", "..TttttT",
];

/// Per frame: contact, passing, contact on the other foot, passing.
const SCARF: [[&str; 3]; 4] = [
    ["rrR.", "rR..", "...."],
    ["rR..", ".rR.", "r..."],
    ["rrR.", "rR..", "...."],
    ["rR..", ".rR.", "r..."],
];

/// The near arm swings against the near leg.
const ARM: [[&str; 3]; 4] = [
    ["...TT", "..TT.", ".ss.."],
    ["....TT", "....TT", "....ss"],
    ["......TT", ".......TT", "........ss"],
    ["....TT", "....TT", "....ss"],
];

const LEGS: [&[&str]; 4] = [
    &["..PP..pp..", ".PP....pp.", "oo......oo", "oo......ooo"],
    &["...pPP", "...pPP", "...pPP", "..oopo", "...ooo"],
    &["..pp..PP..", ".pp....PP.", "oo......oo", "oo......ooo"],
    &["...PPp", "...PPp", "...PPp", "..ooPo", "...ooo"],
];

/// How far the body rises on each frame.
const BOB: [i32; 4] = [0, -1, 0, -1];

/// Grass tufts and stones in the dirt, which slide two pixels a frame as the wanderer walks.
const TUFTS: [i32; 5] = [2, 9, 15, 22, 28];
const STONES: [(i32, i32, u8); 9] = [
    (4, 29, 6),
    (13, 30, 31),
    (20, 29, 6),
    (27, 31, 31),
    (8, 31, 6),
    (17, 31, 6),
    (24, 30, 31),
    (30, 29, 6),
    (1, 30, 31),
];

fn stamp(cel: &mut Cel, art: &[&str], x0: i32, y0: i32) {
    for (row, line) in art.iter().enumerate() {
        for (col, letter) in line.chars().enumerate() {
            let ink = ink(letter);
            if let Some(at) = index(x0 + col as i32, y0 + row as i32)
                && ink != CLEAR
            {
                cel[at] = ink;
            }
        }
    }
}

fn character(frame: usize) -> Cel {
    let mut cel = empty_cel();
    let (x, y) = (12, 16 + BOB[frame]);
    stamp(&mut cel, &TORSO, x, y);
    stamp(&mut cel, &SCARF[frame], x - 2, y + 1);
    stamp(&mut cel, &ARM[frame], x, y + 2);
    stamp(&mut cel, LEGS[frame], x, y + 7);
    stamp(&mut cel, &HEAD, 10, 6 + BOB[frame]);
    cel
}

/// A one-pixel line around everything the character covers.
fn outline(character: &Cel) -> Cel {
    let mut cel = empty_cel();
    for y in 0..SIZE as i32 {
        for x in 0..SIZE as i32 {
            let at = index(x, y).unwrap_or(0);
            let touches = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .filter_map(|(dx, dy)| index(x + dx, y + dy))
                .any(|n| character[n] != CLEAR);
            if character[at] == CLEAR && touches {
                cel[at] = OUTLINE;
            }
        }
    }
    cel
}

fn ground(frame: usize) -> Cel {
    let mut cel = empty_cel();
    let slide = |x: i32| (x - 2 * frame as i32).rem_euclid(SIZE as i32);
    for x in 0..SIZE as i32 {
        for (y, ink) in [
            (27, GRASS),
            (28, GRASS_DARK),
            (29, DIRT),
            (30, DIRT),
            (31, DIRT),
        ] {
            if let Some(at) = index(x, y) {
                cel[at] = ink;
            }
        }
    }
    for x in TUFTS {
        if let Some(at) = index(slide(x), 27) {
            cel[at] = GRASS_DARK;
        }
    }
    for (x, y, ink) in STONES {
        if let Some(at) = index(slide(x), y) {
            cel[at] = ink;
        }
    }
    cel
}

/// The shadow on the grass, wide when both feet are down, and a puff of dust behind the back
/// foot as it lands.
fn effects(frame: usize) -> Cel {
    let mut cel = empty_cel();
    let contact = frame.is_multiple_of(2);
    let (from, to) = if contact { (11, 23) } else { (13, 20) };
    for x in from..to {
        if let Some(at) = index(x, 27) {
            cel[at] = SHADOW;
        }
    }
    let dust: &[(i32, i32, u8)] = if contact {
        &[
            (10, 26, DUST),
            (9, 25, DUST),
            (8, 26, DUST_FAINT),
            (9, 24, DUST_FAINT),
        ]
    } else {
        &[(8, 25, DUST_FAINT), (7, 26, DUST_FAINT)]
    };
    for &(x, y, ink) in dust {
        if let Some(at) = index(x, y) {
            cel[at] = ink;
        }
    }
    cel
}

pub fn sprite() -> Sprite {
    const FRAMES: usize = 4;
    let characters: Vec<Cel> = (0..FRAMES).map(character).collect();
    let layer = |id: u32, name: &str, opacity: u8, cels: Vec<Cel>| Layer {
        opacity,
        cels,
        ..Layer::new(id, name, FRAMES)
    };
    Sprite {
        layers: vec![
            layer(1, "Background", 100, (0..FRAMES).map(ground).collect()),
            layer(2, "Character", 100, characters.clone()),
            layer(3, "Outline", 100, characters.iter().map(outline).collect()),
            layer(4, "Effects", 70, (0..FRAMES).map(effects).collect()),
        ],
        frames: (1..=FRAMES as u32).collect(),
        palette: ENDESGA_32.into_iter().map(Rgb).collect(),
    }
}
