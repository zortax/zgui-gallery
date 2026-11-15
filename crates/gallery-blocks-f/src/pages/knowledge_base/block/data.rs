//! The vault the block opens on: a woodworker's notes about the shop, its tools and projects.
//!
//! Lines are broken at clause boundaries rather than left long, as many people write Markdown
//! (one thought per line): the editor does not wrap lines, and the preview joins them back into
//! paragraphs.

pub const PROJECTS: u32 = 1;
pub const TECHNIQUES: u32 = 2;
pub const TOOLS: u32 = 3;
pub const MATERIALS: u32 = 4;
pub const DAILY: u32 = 5;

/// The folders, all at the top of the vault.
pub const FOLDERS: &[(u32, &str)] = &[
    (PROJECTS, "Projects"),
    (TECHNIQUES, "Techniques"),
    (TOOLS, "Tools"),
    (MATERIALS, "Materials"),
    (DAILY, "Daily"),
];

/// The note the editor opens on, and the tabs open beside it.
pub const OPENING: u32 = 4;
pub const OPEN_TABS: &[u32] = &[4, 8, 11];

/// Every note: its id, its folder (none at the top), its title and its text.
pub const NOTES: &[(u32, Option<u32>, &str, &str)] = &[
    (1, None, "Home", HOME),
    (2, None, "Shop inventory", SHOP_INVENTORY),
    (3, None, "Wishlist", WISHLIST),
    (4, Some(PROJECTS), "Walnut side table", WALNUT_SIDE_TABLE),
    (5, Some(PROJECTS), "Shaker step stool", SHAKER_STEP_STOOL),
    (6, Some(PROJECTS), "Workbench rebuild", WORKBENCH_REBUILD),
    (
        7,
        Some(PROJECTS),
        "Cutting boards for Christmas",
        CUTTING_BOARDS,
    ),
    (8, Some(TECHNIQUES), "Mortise and tenon", MORTISE_AND_TENON),
    (9, Some(TECHNIQUES), "Dovetails by hand", DOVETAILS_BY_HAND),
    (10, Some(TECHNIQUES), "Sharpening", SHARPENING),
    (
        11,
        Some(TECHNIQUES),
        "Finishing with oil",
        FINISHING_WITH_OIL,
    ),
    (12, Some(TECHNIQUES), "Glue-ups", GLUE_UPS),
    (13, Some(TECHNIQUES), "Wood movement", WOOD_MOVEMENT),
    (14, Some(TOOLS), "Hand planes", HAND_PLANES),
    (15, Some(TOOLS), "Chisels", CHISELS),
    (16, Some(TOOLS), "Table saw", TABLE_SAW),
    (17, Some(TOOLS), "Router table", ROUTER_TABLE),
    (18, Some(TOOLS), "Marking gauge", MARKING_GAUGE),
    (19, Some(MATERIALS), "Black walnut", BLACK_WALNUT),
    (20, Some(MATERIALS), "White oak", WHITE_OAK),
    (21, Some(MATERIALS), "Cherry", CHERRY),
    (22, Some(MATERIALS), "Lumber yards", LUMBER_YARDS),
    (23, Some(DAILY), "2026-10-12", DAY_12),
    (24, Some(DAILY), "2026-10-14", DAY_14),
    (25, Some(DAILY), "2026-10-16", DAY_16),
];

const HOME: &str = r##"---
tags: [index]
created: 2025-03-08
---
Everything about the shop,
in one place. Start here when
you lose the thread.

## Projects
- [[Walnut side table]], underway
- [[Cutting boards for Christmas]]
- [[Workbench rebuild]], in spring
- [[Shaker step stool]], done

## Learning
- Joinery: [[Mortise and tenon]],
  [[Dovetails by hand]]
- [[Sharpening]] before anything
- [[Finishing with oil]]
- [[Glue-ups]] and [[Wood movement]]

## Shop
- [[Shop inventory]], [[Wishlist]]
- Wood: [[Black walnut]],
  [[Cherry]], [[White oak]]
- Where to buy: [[Lumber yards]]

## Journal
Recent days: [[2026-10-16]],
[[2026-10-14]] and [[2026-10-12]].
"##;

const SHOP_INVENTORY: &str = r##"---
tags: [shop]
updated: 2026-10-16
---
## Consumables
- [x] Titebond II, 1 l
- [ ] Sandpaper 180 and 240 — low
- [ ] Hard-wax oil — half a tin left
- [x] Paste wax
- [ ] Glue brushes

## Clamps
- 6 parallel clamps, 1000 mm
- 8 F-clamps, 600 mm
- 4 pipe clamps

Enough for most [[Glue-ups]],
not for the top of the
[[Workbench rebuild]].
"##;

const WISHLIST: &str = r##"---
tags: [shop]
---
In order of how much I want them:

1. [[Low-angle jack plane]]
2. [[Bandsaw]], for resawing walnut
3. Two more parallel clamps
4. A proper dovetail saw

Budget for the year: **€600**.
See [[Shop inventory]] for what
is already here.
"##;

const WALNUT_SIDE_TABLE: &str = r##"---
tags: [project, furniture]
status: in progress
started: 2026-09-20
wood: "[[Black walnut]]"
---
A small table for the reading chair.
Four legs, aprons and one drawer.

> [!tip] Design rule
> The top overhangs the aprons
> by 30 mm on every side. Legs
> taper on the inside faces only.

## Cut list
| Part   | Qty | mm         |
| ------ | --- | ---------- |
| Top    | 1   | 520×420×22 |
| Legs   | 4   | 560×38×38  |
| Aprons | 4   | 380×90×20  |
| Drawer | 1   | 340×70×15  |

## Joinery
Haunched [[Mortise and tenon]]
at every leg. Mortises are 8 mm,
laid out with the [[Marking gauge]]
from the face side.
The drawer front gets half-blind
[[Dovetails by hand|dovetails]].

## Finish
[[Finishing with oil]], three coats,
then paste wax. Test on offcuts
first: walnut darkens a lot.

## Tasks
- [x] Mill the legs to 38 mm square
- [x] Cut the tapers
- [x] Chop eight mortises
- [ ] Cut tenons on the aprons
- [ ] Dry fit and check for square
- [ ] Glue up the base,
      see [[Glue-ups]]
- [ ] Flatten and fit the top

Log: [[2026-10-12]], [[2026-10-16]]
"##;

const SHAKER_STEP_STOOL: &str = r##"---
tags: [project, furniture, done]
status: finished
finished: 2026-06-14
---
A two-step stool in [[Cherry]],
after a Shaker original.

## What went well
- Through [[Dovetails by hand]]
  on the sides, gaps under 0.2 mm
- Cherry took the oil beautifully,
  see [[Finishing with oil]]

## What I would change
- A wider stance: it rocks a little
  when you step off sideways
- Drill the hand hole first,
  then pare to the line
- Sharpen more often. Really.
  See [[Sharpening]].

> Measure twice, cut once,
> then plane off what you got wrong.
> — written above Grandpa's bench
"##;

const WORKBENCH_REBUILD: &str = r##"---
tags: [project, shop, planned]
status: planned
---
The old bench racks when I plane.
The plan is a heavy Roubo-style top.

## Requirements
- Top 75 mm thick, 1800 × 600 mm
- A leg vise and a planing stop
- Dog holes on a 100 mm grid
- A shelf for the [[Hand planes]]

## Material
Laminated construction lumber,
or [[White oak]] if there is
the budget for it.
Ask at [[Lumber yards]] for offcuts.

## Open questions
- [ ] A split top or one slab?
- [ ] Draw-bore the base joints?
      See [[Mortise and tenon]].
- [ ] How many clamps for the top?
      See [[Glue-ups]].
"##;

const CUTTING_BOARDS: &str = r##"---
tags: [project, gifts]
status: in progress
due: 2026-12-15
---
Six end-grain boards for the family.
Strips of [[Black walnut]],
[[Cherry]] and maple in
a checkerboard.

## Steps
1. Rip strips at 45 mm on the
   [[Table saw]]
2. First glue-up, then crosscut
3. Rotate, second glue-up
4. Flatten with the router sled,
   see [[Router table]]
5. Mineral oil and board butter

## Who gets one
- [x] Mum
- [x] Jonas
- [ ] Lea and Sam
- [ ] Aunt Margit
- [ ] The neighbours
- [ ] One to keep #idea

End grain is kind to knives,
but it moves a lot:
see [[Wood movement]].
"##;

const MORTISE_AND_TENON: &str = r##"---
tags: [technique, joinery]
---
The workhorse joint for frames,
tables and chairs.

## Proportions
- Tenon a third of the stock
- Mortise 5 mm short of the width
- Shoulders all the way around

## Chopping the mortise
1. Lay out with a [[Marking gauge]]
2. Chop with a mortise chisel,
   see [[Chisels]]
3. Lever out the waste, and work
   to the middle from both ends

## Cutting the tenon
Saw the cheeks just proud,
then pare with a shoulder plane
until it slides in by hand.

> [!warning] Dry fits
> Never force a dry fit.
> A split leg is a new leg.

Used in the [[Walnut side table]]
and the [[Workbench rebuild]].
"##;

const DOVETAILS_BY_HAND: &str = r##"---
tags: [technique, joinery]
---
Tails first. Always tails first.

## Layout
- 1:6 for softwood, 1:8 for hardwood
- Half pins at the edges, never
  thinner than 5 mm
- Mark the waste with an X,
  every single time

## Sawing
Saw on the waste side of the line.
Let the saw do the work: a fine
rip-filed dovetail saw is enough.

## Chopping
Chop halfway from each face
with a sharp chisel
(see [[Sharpening]]).

Practice joints: 14. #practice
The best one went into the
[[Shaker step stool]].
"##;

const SHARPENING: &str = r##"---
tags: [technique, basics]
---
Sharp is the whole game.
Hone often, grind rarely.

## Progression
```text
1000  flatten, remove chips
4000  refine the bevel
8000  polish
strop  green compound, 20 passes
```

## Angles
- Bench chisels 25°, micro bevel 30°
- Plane irons 25°, micro bevel 30°
- Mortise chisel 30°, flat

> [!tip]
> Flatten the stones every session.
> A dished stone rounds the edge.

Applies to the [[Chisels]] and
every iron in the [[Hand planes]].
"##;

const FINISHING_WITH_OIL: &str = r##"---
tags: [technique, finishing]
---
Hard-wax oil or Danish oil,
wiped on and wiped off.
Forgiving, and easy to repair.

## Schedule
```text
day 1  sand to 180, raise grain
day 1  sand 240, first coat
day 2  second coat, 400 pad
day 4  third coat
day 7  paste wax, buff
```

## Notes
- Wipe off **all** the excess
  after 15 minutes, or it goes gummy
- Oily rags can catch fire: lay them
  flat outside to dry #safety
- [[Black walnut]] darkens a lot,
  [[Cherry]] ambers over months

Used on the [[Walnut side table]]
and the [[Shaker step stool]].
"##;

const GLUE_UPS: &str = r##"---
tags: [technique, basics]
---
Rehearse every glue-up dry,
with the clamps set, before
any glue comes out.

## Checklist
- [ ] Cauls and parchment ready
- [ ] Clamps opened to size
- [ ] A damp rag and a scraper
- [ ] Diagonals checked for square

## Open time
| Glue        | Open   | Clamp  |
| ----------- | ------ | ------ |
| Titebond II | 5 min  | 30 min |
| Hide glue   | 20 min | 12 h   |
| Epoxy       | 25 min | 24 h   |

Too much pressure starves the joint.
Even squeeze-out is the goal.

Read [[Wood movement]] before
gluing anything cross-grain.
"##;

const WOOD_MOVEMENT: &str = r##"---
tags: [technique, theory]
---
Wood moves across the grain and
hardly at all along it.
Design for it, or it will crack.

## Rules of thumb
- Flat-sawn moves about twice
  as much as quarter-sawn
- Allow about 3 mm per 300 mm
  of width for the seasons
- Never glue a wide top down:
  use buttons or figure-8s

## Species
- [[White oak]], quartered: stable
- [[Cherry]]: moderate
- [[Black walnut]]: moderate

Matters for the top of the
[[Walnut side table]] and for the
[[Cutting boards for Christmas]].
"##;

const HAND_PLANES: &str = r##"---
tags: [tools, hand-tools]
---
## In the till
- No. 4 smoother, the daily driver
- No. 5 jack, for rough work
- No. 7 jointer, for edges and tops
- A block plane, for chamfers
- A shoulder plane, for tenons

## Setup
1. Flatten the sole only where
   it matters: toe, mouth, heel
2. Hone the iron, see [[Sharpening]]
3. Set the chipbreaker 0.5 mm back

Still missing a low-angle jack,
see the [[Wishlist]].
"##;

const CHISELS: &str = r##"---
tags: [tools, hand-tools]
---
## The set
- Bench chisels, 6 to 25 mm
- A mortise chisel, 8 mm
- A long paring chisel, 25 mm

Keep them sharp ([[Sharpening]])
and keep the backs flat.

Used for [[Mortise and tenon]]
and [[Dovetails by hand]].

- [ ] Sew a tool roll for the
      bench chisels
"##;

const TABLE_SAW: &str = r##"---
tags: [tools, machines]
---
A contractor saw, 254 mm blade.

> [!warning] Safety
> The riving knife stays on.
> Push sticks within reach.
> Stand out of the kickback line.

## Blades
- 24 teeth, rip, for thick hardwood
- 60 teeth, crosscut, for plywood

## Jigs
- A crosscut sled, squared with
  the five-cut method
- A taper jig, made for the legs
  of the [[Walnut side table]]
"##;

const ROUTER_TABLE: &str = r##"---
tags: [tools, machines]
---
Shop-made, with a 1400 W router
under an aluminium plate.

## Bits in use
- 6 mm straight, for grooves
- 45° chamfer
- A 50 mm flattening bit, for the
  [[Cutting boards for Christmas]]

- [ ] Add dust collection to
      the fence #shop
"##;

const MARKING_GAUGE: &str = r##"---
tags: [tools, hand-tools]
---
A wheel gauge beats a pin gauge
across the grain: it cuts the fibres
instead of tearing them.

Set it once, and mark every part
from the reference face.
Fewer settings, fewer mistakes.

Essential for [[Mortise and tenon]]
and [[Dovetails by hand]].
"##;

const BLACK_WALNUT: &str = r##"---
tags: [wood, hardwood]
density: 610 kg/m³
---
Rich brown heartwood, pale sapwood.
A joy to work with hand tools.

- Darkens with oil, lightens in sun
- The dust irritates: wear a mask
- Steamed boards look flat and grey

From the [[Lumber yards]]:
Holzhof Brandt keeps 27 mm boards.

Projects: [[Walnut side table]],
[[Cutting boards for Christmas]].
"##;

const WHITE_OAK: &str = r##"---
tags: [wood, hardwood]
density: 750 kg/m³
---
Hard, heavy and ring-porous.
Quarter-sawn boards show ray fleck.

- Very stable when quarter-sawn,
  see [[Wood movement]]
- Turns black near wet iron
- Glues well with PVA

A candidate for the
[[Workbench rebuild]].
"##;

const CHERRY: &str = r##"---
tags: [wood, hardwood]
density: 580 kg/m³
---
Pink when cut, and a deep red-brown
after a year in the light.
It burns on the router, so take
light passes.

- Blotches under stain: use oil,
  see [[Finishing with oil]]
- Lovely for small furniture

Used in the [[Shaker step stool]]
and the Christmas boards:
[[Cutting boards for Christmas]].
"##;

const LUMBER_YARDS: &str = r##"---
tags: [shop, suppliers]
---
| Yard           | Good for        |
| -------------- | --------------- |
| Holzhof Brandt | walnut, cherry  |
| Sägewerk Ott   | oak, rough sawn |
| DIY store      | pine, plywood   |

Call Ott before going:
they close at noon on Saturdays.

Wood: [[Black walnut]], [[Cherry]],
[[White oak]].
"##;

const DAY_12: &str = r##"---
tags: [daily]
---
Three hours in the shop.

- Chopped the eight mortises
  for the [[Walnut side table]].
  Two came out a hair wide;
  the glue will fill them.
- Honed the mortise chisel
  halfway, see [[Sharpening]]

#idea A guide block for mortising.
"##;

const DAY_14: &str = r##"---
tags: [daily]
---
No shop time today. Read up on
[[Wood movement]] and drew the
buttons for the table top.

- [ ] Order hard-wax oil
- [x] Call Sägewerk Ott about oak
"##;

const DAY_16: &str = r##"---
tags: [daily]
---
Tenons on two aprons of the
[[Walnut side table]]. The shoulder
plane made all the difference.

- [x] Aprons 1 and 2 fitted
- [ ] Aprons 3 and 4
- [ ] Glue up the base on Saturday,
      and read [[Glue-ups]] again

Started thinking about the
[[Cutting boards for Christmas]].
"##;
