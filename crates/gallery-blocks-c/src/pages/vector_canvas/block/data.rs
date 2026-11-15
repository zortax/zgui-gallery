//! The document the canvas opens with: two screens of a travel app, Wayfarer, drawn from
//! frames, rectangles, ellipses, text, a few vector paths and image placeholders.

use super::geometry::Rect;
use super::shape::{Align, Family, Kind, PathData, Rgb, Shape, Text};
use super::tree;

pub const FILE: &str = "Wayfarer — App";
pub const PAGE: &str = "Screens";

const INK: u32 = 0x14161A;
const MUTED: u32 = 0x6B6F76;
const PINE: u32 = 0x1F3B2D;
const MOSS: u32 = 0x2F6B4F;
const LINE: u32 = 0xE4E1DA;
const WHITE: u32 = 0xFFFFFF;

/// The colours the swatch popovers offer: the document's own, then a neutral ramp.
pub const SWATCHES: [u32; 18] = [
    INK, MUTED, PINE, MOSS, 0xE5484D, 0xF2E3C6, 0xE8B4A0, 0xC9D6CF, 0xB7CBD6, 0xDDE8DF, 0x2F6FEB,
    0xF59E0B, WHITE, 0xF7F5F0, 0xF4F2ED, LINE, 0x9A9EA5, 0x3A3D42,
];

/// The page colours the page panel offers; `None` is the editor's own canvas colour.
pub const PAGE_COLOURS: [Option<u32>; 6] = [
    None,
    Some(0xF5F5F5),
    Some(0xE9E6DF),
    Some(0x1E1E1E),
    Some(0x0F1A14),
    Some(0xDDE3EA),
];

/// Icons, written in boxes of their own.
const SIGNAL: &str = "M0 9 L3 9 L3 12 L0 12 Z M5 6 L8 6 L8 12 L5 12 Z M10 3 L13 3 L13 12 L10 12 Z \
                      M15 0 L18 0 L18 12 L15 12 Z";
const SEARCH: &str = "M16 9 C16 12.866 12.866 16 9 16 C5.134 16 2 12.866 2 9 C2 5.134 5.134 2 9 2 \
                      C12.866 2 16 5.134 16 9 Z M14.2 14.2 L19 19";
const HEART: &str = "M9 16 C9 16 0 10.5 0 4.8 C0 2 2.2 0 4.8 0 C6.6 0 8.1 1 9 2.4 C9.9 1 11.4 0 \
                     13.2 0 C15.8 0 18 2 18 4.8 C18 10.5 9 16 9 16 Z";
const HOME: &str = "M3 10 L12 3 L21 10 L21 21 L14 21 L14 14 L10 14 L10 21 L3 21 Z";
const COMPASS: &str = "M22 12 C22 17.523 17.523 22 12 22 C6.477 22 2 17.523 2 12 C2 6.477 6.477 2 \
                       12 2 C17.523 2 22 6.477 22 12 Z M16 8 L13.5 13.5 L8 16 L10.5 10.5 Z";
const BOOKMARK: &str = "M6 3 L18 3 L18 21 L12 16.5 L6 21 Z";
const USER: &str = "M12 12 C14.761 12 17 9.761 17 7 C17 4.239 14.761 2 12 2 C9.239 2 7 4.239 7 7 \
                    C7 9.761 9.239 12 12 12 Z M3 22 C3 17.582 7.03 14 12 14 C16.97 14 21 17.582 21 22";
const CHEVRON_LEFT: &str = "M13 4 L7 10 L13 16";
const SHARE: &str = "M10 13 L10 3 M6 7 L10 3 L14 7 M4 11 L4 17 L16 17 L16 11";
const STAR: &str = "M6 0 L7.76 3.57 L11.71 4.15 L8.85 6.93 L9.53 10.85 L6 9 L2.47 10.85 \
                    L3.15 6.93 L0.29 4.15 L4.24 3.57 Z";
const ROUTE: &str = "M0 52 C40 60 60 10 110 20 C160 30 170 58 220 48 C260 40 270 8 300 6";

struct Build {
    shapes: Vec<Shape>,
}

impl Build {
    fn add(&mut self, parent: Option<u32>, kind: Kind, name: &str, r: [f64; 4]) -> &mut Shape {
        let id = self.shapes.len() as u32 + 1;
        let mut shape = Shape::new(id, kind, name, Rect::new(r[0], r[1], r[2], r[3]));
        shape.parent = parent;
        self.shapes.push(shape);
        self.shapes.last_mut().expect("just pushed")
    }

    fn container(&mut self, parent: Option<u32>, kind: Kind, name: &str, r: [f64; 4]) -> u32 {
        self.add(parent, kind, name, r).id
    }

    fn group(&mut self, parent: u32, name: &str) -> u32 {
        self.container(Some(parent), Kind::Group, name, [0.0; 4])
    }

    fn text(
        &mut self,
        parent: u32,
        content: &str,
        r: [f64; 4],
        size: f64,
        weight: u16,
    ) -> &mut Shape {
        let shape = self.add(Some(parent), Kind::Text, content, r);
        shape.fill = Some(Rgb(INK));
        shape.text = Some(Text {
            content: content.to_owned(),
            family: Family::Inter,
            size,
            weight,
            align: Align::Start,
            leading: 1.3,
        });
        shape
    }

    fn path(&mut self, parent: u32, name: &str, r: [f64; 4], d: &str, size: f64) -> &mut Shape {
        let shape = self.add(Some(parent), Kind::Path, name, r);
        shape.path = Some(PathData {
            d: d.to_owned(),
            size: (size, size * r[3] / r[2]),
        });
        shape
    }
}

/// Small setters that read well in a long list of shapes.
trait Paint {
    fn fill(&mut self, rgb: u32) -> &mut Self;
    fn stroke(&mut self, rgb: u32, width: f64) -> &mut Self;
    fn radius(&mut self, radius: f64) -> &mut Self;
    fn family(&mut self, family: Family) -> &mut Self;
    fn align(&mut self, align: Align) -> &mut Self;
    fn leading(&mut self, leading: f64) -> &mut Self;
    fn opacity(&mut self, opacity: f64) -> &mut Self;
    fn hidden(&mut self) -> &mut Self;
    fn locked(&mut self) -> &mut Self;
}

impl Paint for Shape {
    fn fill(&mut self, rgb: u32) -> &mut Self {
        self.fill = Some(Rgb(rgb));
        self
    }
    fn stroke(&mut self, rgb: u32, width: f64) -> &mut Self {
        self.stroke = Some(Rgb(rgb));
        self.stroke_width = width;
        self
    }
    fn radius(&mut self, radius: f64) -> &mut Self {
        self.radius = radius;
        self
    }
    fn family(&mut self, family: Family) -> &mut Self {
        if let Some(text) = &mut self.text {
            text.family = family;
        }
        self
    }
    fn align(&mut self, align: Align) -> &mut Self {
        if let Some(text) = &mut self.text {
            text.align = align;
        }
        self
    }
    fn leading(&mut self, leading: f64) -> &mut Self {
        if let Some(text) = &mut self.text {
            text.leading = leading;
        }
        self
    }
    fn opacity(&mut self, opacity: f64) -> &mut Self {
        self.opacity = opacity;
        self
    }
    fn hidden(&mut self) -> &mut Self {
        self.visible = false;
        self
    }
    fn locked(&mut self) -> &mut Self {
        self.locked = true;
        self
    }
}

pub fn document() -> Vec<Shape> {
    let mut b = Build { shapes: Vec::new() };
    home(&mut b);
    trip(&mut b);
    let mut shapes = b.shapes;
    tree::refit(&mut shapes);
    shapes
}

fn home(b: &mut Build) {
    let home = b.container(None, Kind::Frame, "Home", [0.0, 0.0, 390.0, 844.0]);
    b.shapes[home as usize - 1].fill = Some(Rgb(0xF7F5F0));

    let status = b.group(home, "Status bar");
    b.text(status, "9:41", [28.0, 14.0, 48.0, 20.0], 15.0, 600);
    b.path(status, "Signal", [300.0, 18.0, 18.0, 12.0], SIGNAL, 18.0)
        .fill(INK);
    b.add(
        Some(status),
        Kind::Rectangle,
        "Battery",
        [326.0, 17.0, 26.0, 13.0],
    )
    .stroke(INK, 1.5)
    .radius(4.0)
    .opacity(0.9);
    b.add(
        Some(status),
        Kind::Rectangle,
        "Charge",
        [328.5, 19.5, 17.0, 8.0],
    )
    .fill(INK)
    .radius(2.0);

    b.text(
        home,
        "Good morning, Maya",
        [24.0, 62.0, 280.0, 34.0],
        26.0,
        600,
    )
    .family(Family::SpaceGrotesk);
    b.text(
        home,
        "Where are we heading this spring?",
        [24.0, 100.0, 280.0, 20.0],
        15.0,
        400,
    )
    .fill(MUTED);
    b.add(
        Some(home),
        Kind::Ellipse,
        "Avatar",
        [326.0, 60.0, 40.0, 40.0],
    )
    .fill(0xE8B4A0)
    .stroke(WHITE, 2.0);

    let search = b.group(home, "Search");
    b.add(
        Some(search),
        Kind::Rectangle,
        "Field",
        [24.0, 140.0, 342.0, 48.0],
    )
    .fill(WHITE)
    .stroke(LINE, 1.0)
    .radius(14.0);
    b.path(
        search,
        "Search icon",
        [40.0, 154.0, 20.0, 20.0],
        SEARCH,
        20.0,
    )
    .stroke(0x8A8E95, 2.0);
    b.text(
        search,
        "Search destinations",
        [70.0, 154.0, 200.0, 20.0],
        15.0,
        400,
    )
    .fill(0x8A8E95);

    b.text(home, "Featured", [24.0, 212.0, 200.0, 24.0], 18.0, 600);
    b.text(home, "See all", [300.0, 214.0, 66.0, 20.0], 14.0, 500)
        .fill(MOSS)
        .align(Align::End);

    let card = b.group(home, "Featured card");
    b.add(
        Some(card),
        Kind::Image,
        "seceda-ridge.jpg",
        [24.0, 248.0, 342.0, 228.0],
    )
    .fill(0xC9D6CF)
    .radius(22.0);
    b.add(
        Some(card),
        Kind::Rectangle,
        "Rating pill",
        [40.0, 264.0, 64.0, 28.0],
    )
    .fill(WHITE)
    .radius(14.0)
    .opacity(0.92);
    b.path(card, "Star", [52.0, 272.0, 12.0, 12.0], STAR, 12.0)
        .fill(0xF59E0B);
    b.text(card, "4.9", [68.0, 268.0, 28.0, 20.0], 13.0, 600);
    b.add(
        Some(card),
        Kind::Ellipse,
        "Like button",
        [318.0, 260.0, 36.0, 36.0],
    )
    .fill(WHITE);
    b.path(card, "Heart", [327.0, 270.0, 18.0, 16.0], HEART, 18.0)
        .fill(0xE5484D);
    b.text(card, "Seceda Ridge", [24.0, 488.0, 220.0, 26.0], 19.0, 600);
    b.text(
        card,
        "Dolomites, Italy · 3 nights",
        [24.0, 516.0, 260.0, 20.0],
        14.0,
        400,
    )
    .fill(MUTED);
    b.text(card, "€240", [286.0, 490.0, 80.0, 24.0], 18.0, 700)
        .fill(MOSS)
        .align(Align::End);

    b.text(home, "Categories", [24.0, 560.0, 200.0, 24.0], 18.0, 600);
    let chips = [
        ("Hiking", 24.0, 96.0, true),
        ("Lakes", 130.0, 88.0, false),
        ("Villages", 228.0, 110.0, false),
    ];
    for (label, x, w, active) in chips {
        let chip = b.group(home, &format!("Chip / {label}"));
        let pill = b.add(Some(chip), Kind::Rectangle, "Pill", [x, 596.0, w, 40.0]);
        pill.radius(20.0);
        if active {
            pill.fill(PINE);
        } else {
            pill.fill(WHITE).stroke(LINE, 1.0);
        }
        b.text(chip, label, [x, 606.0, w, 20.0], 14.0, 500)
            .fill(if active { WHITE } else { INK })
            .align(Align::Center);
    }

    let promo = b.group(home, "Promo banner");
    b.add(
        Some(promo),
        Kind::Rectangle,
        "Banner",
        [24.0, 656.0, 342.0, 76.0],
    )
    .fill(0xF2E3C6)
    .radius(18.0);
    b.text(
        promo,
        "Spring escape: 15% off cabins",
        [44.0, 672.0, 270.0, 20.0],
        15.0,
        600,
    );
    b.text(
        promo,
        "Book before 30 April",
        [44.0, 696.0, 200.0, 18.0],
        13.0,
        400,
    )
    .fill(0x7A6440);

    let tabs = b.group(home, "Tab bar");
    b.add(
        Some(tabs),
        Kind::Rectangle,
        "Bar",
        [0.0, 760.0, 390.0, 84.0],
    )
    .fill(WHITE)
    .stroke(0xECE9E2, 1.0);
    b.path(tabs, "Home", [37.0, 780.0, 24.0, 24.0], HOME, 24.0)
        .fill(PINE);
    b.path(tabs, "Explore", [134.0, 780.0, 24.0, 24.0], COMPASS, 24.0)
        .stroke(0x9A9EA5, 2.0);
    b.path(tabs, "Saved", [232.0, 780.0, 24.0, 24.0], BOOKMARK, 24.0)
        .stroke(0x9A9EA5, 2.0);
    b.path(tabs, "Profile", [329.0, 780.0, 24.0, 24.0], USER, 24.0)
        .stroke(0x9A9EA5, 2.0);
    b.add(
        Some(tabs),
        Kind::Ellipse,
        "Active dot",
        [46.0, 812.0, 6.0, 6.0],
    )
    .fill(PINE);
}

fn trip(b: &mut Build) {
    let x = 470.0;
    let trip = b.container(None, Kind::Frame, "Trip details", [x, 0.0, 390.0, 844.0]);
    b.shapes[trip as usize - 1].fill = Some(Rgb(WHITE));

    b.add(
        Some(trip),
        Kind::Image,
        "lago-di-braies.jpg",
        [x, 0.0, 390.0, 360.0],
    )
    .fill(0xB7CBD6)
    .locked();

    let actions = b.group(trip, "Top actions");
    b.add(
        Some(actions),
        Kind::Ellipse,
        "Back",
        [x + 20.0, 52.0, 40.0, 40.0],
    )
    .fill(WHITE);
    b.path(
        actions,
        "Chevron",
        [x + 30.0, 62.0, 20.0, 20.0],
        CHEVRON_LEFT,
        20.0,
    )
    .stroke(INK, 2.0);
    b.add(
        Some(actions),
        Kind::Ellipse,
        "Share",
        [x + 330.0, 52.0, 40.0, 40.0],
    )
    .fill(WHITE);
    b.path(
        actions,
        "Share icon",
        [x + 340.0, 62.0, 20.0, 20.0],
        SHARE,
        20.0,
    )
    .stroke(INK, 2.0);

    b.add(
        Some(trip),
        Kind::Rectangle,
        "Sheet",
        [x, 324.0, 390.0, 520.0],
    )
    .fill(WHITE)
    .radius(28.0);
    b.add(
        Some(trip),
        Kind::Rectangle,
        "Grabber",
        [x + 175.0, 336.0, 40.0, 5.0],
    )
    .fill(0xDAD7D0)
    .radius(3.0);
    b.text(
        trip,
        "Lago di Braies Loop",
        [x + 24.0, 360.0, 320.0, 34.0],
        26.0,
        700,
    )
    .family(Family::SpaceGrotesk);
    b.text(
        trip,
        "South Tyrol, Italy",
        [x + 24.0, 398.0, 240.0, 20.0],
        15.0,
        400,
    )
    .fill(MUTED);

    let stats = b.group(trip, "Stats");
    b.add(
        Some(stats),
        Kind::Rectangle,
        "Panel",
        [x + 24.0, 434.0, 342.0, 76.0],
    )
    .fill(0xF4F2ED)
    .radius(18.0);
    for (i, (value, label)) in [
        ("3.6 km", "Distance"),
        ("1 h 20", "Duration"),
        ("Easy", "Level"),
    ]
    .into_iter()
    .enumerate()
    {
        let cx = x + 44.0 + i as f64 * 112.0;
        b.text(stats, value, [cx, 450.0, 96.0, 22.0], 17.0, 600);
        b.text(stats, label, [cx, 474.0, 96.0, 18.0], 12.0, 400)
            .fill(MUTED);
    }

    b.text(trip, "About", [x + 24.0, 534.0, 200.0, 24.0], 18.0, 600);
    b.text(
        trip,
        "A flat trail around the emerald lake below the Seekofel, with rowing boats on the \
         north shore and coffee at the boathouse.",
        [x + 24.0, 564.0, 342.0, 66.0],
        15.0,
        400,
    )
    .fill(0x4B4F56)
    .leading(1.45);

    let map = b.group(trip, "Map");
    b.add(
        Some(map),
        Kind::Rectangle,
        "Terrain",
        [x + 24.0, 648.0, 342.0, 92.0],
    )
    .fill(0xDDE8DF)
    .radius(18.0);
    b.path(map, "Route", [x + 44.0, 662.0, 300.0, 64.0], ROUTE, 300.0)
        .stroke(MOSS, 3.0);
    b.add(
        Some(map),
        Kind::Ellipse,
        "Start",
        [x + 38.0, 708.0, 12.0, 12.0],
    )
    .fill(MOSS)
    .stroke(WHITE, 2.0);
    b.add(
        Some(map),
        Kind::Ellipse,
        "Finish",
        [x + 338.0, 662.0, 12.0, 12.0],
    )
    .fill(0xE5484D)
    .stroke(WHITE, 2.0);
    b.add(
        Some(map),
        Kind::Rectangle,
        "Safe area",
        [x + 32.0, 656.0, 326.0, 76.0],
    )
    .stroke(0xE5484D, 1.0)
    .radius(12.0)
    .hidden();

    let button = b.group(trip, "Book button");
    b.add(
        Some(button),
        Kind::Rectangle,
        "Button",
        [x + 24.0, 764.0, 342.0, 56.0],
    )
    .fill(PINE)
    .radius(16.0);
    b.text(
        button,
        "Book for €240",
        [x + 24.0, 781.0, 342.0, 22.0],
        16.0,
        600,
    )
    .fill(WHITE)
    .align(Align::Center);
}
