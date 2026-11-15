//! What the capture is of: the functions its spans are named after, and the threads that ran them.

/// Which stage of a frame a function belongs to. Spans are coloured by stage, and each stage is
/// one canvas, so the style sheet decides the colours.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Stage {
    Frame,
    React,
    Layout,
    Text,
    Paint,
    Present,
    Decode,
    Gc,
}

impl Stage {
    pub const ALL: [Stage; 8] = [
        Stage::Frame,
        Stage::React,
        Stage::Layout,
        Stage::Text,
        Stage::Paint,
        Stage::Present,
        Stage::Decode,
        Stage::Gc,
    ];

    /// The name the style sheet knows the stage by.
    pub fn key(self) -> &'static str {
        match self {
            Stage::Frame => "frame",
            Stage::React => "react",
            Stage::Layout => "layout",
            Stage::Text => "text",
            Stage::Paint => "paint",
            Stage::Present => "present",
            Stage::Decode => "decode",
            Stage::Gc => "gc",
        }
    }
}

/// An instrumented function: what its span is called and where the span is opened.
pub struct Func {
    pub name: &'static str,
    pub source: &'static str,
    pub stage: Stage,
}

/// A function, by its index into [`FUNCS`].
pub type FuncId = u16;

pub const FRAME: FuncId = 0;
pub const FLUSH: FuncId = 1;
pub const EFFECTS: FuncId = 2;
pub const KEYED: FuncId = 3;
pub const STYLE: FuncId = 4;
pub const CASCADE: FuncId = 5;
pub const LAYOUT: FuncId = 6;
pub const FLEX: FuncId = 7;
pub const LINES: FuncId = 8;
pub const SHAPING: FuncId = 9;
pub const PAINT: FuncId = 10;
pub const DISPLAY: FuncId = 11;
pub const DECODE: FuncId = 12;
pub const INFLATE: FuncId = 13;
pub const RESIZE: FuncId = 14;
pub const GC: FuncId = 15;
pub const RENDER: FuncId = 16;
pub const RASTER: FuncId = 17;
pub const ENCODE: FuncId = 18;
pub const ATLAS: FuncId = 19;
pub const PRESENT: FuncId = 20;
pub const SUBMIT: FuncId = 21;
pub const FALLBACK: FuncId = 22;

const fn func(name: &'static str, source: &'static str, stage: Stage) -> Func {
    Func {
        name,
        source,
        stage,
    }
}

pub const FUNCS: [Func; 23] = [
    func(
        "frame",
        "zgui-runtime/src/window/frame.rs:212",
        Stage::Frame,
    ),
    func(
        "reactive flush",
        "zgui-reactive/src/executor/frame.rs:64",
        Stage::React,
    ),
    func(
        "run effects",
        "zgui-reactive/src/executor/ui_thread.rs:31",
        Stage::React,
    ),
    func(
        "keyed diff",
        "zgui-view/src/flow/each/reconcile.rs:42",
        Stage::React,
    ),
    func(
        "style",
        "zgui-style/src/engine/restyle.rs:118",
        Stage::Layout,
    ),
    func(
        "cascade",
        "zgui-style/src/engine/stylist.rs:37",
        Stage::Layout,
    ),
    func("layout", "zgui-layout/src/tree/engine.rs:97", Stage::Layout),
    func(
        "flex",
        "zgui-layout/src/tree/executor.rs:203",
        Stage::Layout,
    ),
    func(
        "line breaking",
        "zgui-layout/src/inline/lines.rs:88",
        Stage::Text,
    ),
    func(
        "text shaping",
        "zgui-text-parley/src/shape/shaper.rs:61",
        Stage::Text,
    ),
    func("paint", "zgui-paint/src/emit/paint.rs:52", Stage::Paint),
    func(
        "display list",
        "zgui-paint/src/walk/mod.rs:311",
        Stage::Paint,
    ),
    func("image decode", "zgui-image/src/fused.rs:23", Stage::Decode),
    func("png inflate", "zgui-image/src/fused.rs:47", Stage::Decode),
    func(
        "thumbnail resize",
        "zgui-image/src/fused.rs:66",
        Stage::Decode,
    ),
    func("gc", "zgui-arena/src/chunk/recycle.rs:74", Stage::Gc),
    func(
        "render",
        "zgui-render-wgpu/src/renderer/frame.rs:140",
        Stage::Frame,
    ),
    func(
        "raster",
        "zgui-render-vector-vello/src/raster/mod.rs:88",
        Stage::Paint,
    ),
    func(
        "encode paths",
        "zgui-render-vector-vello/src/raster/encode.rs:45",
        Stage::Paint,
    ),
    func(
        "glyph atlas",
        "zgui-render-wgpu/src/atlas_backend/sink.rs:117",
        Stage::Text,
    ),
    func(
        "present",
        "zgui-render-wgpu/src/frame/present.rs:14",
        Stage::Present,
    ),
    func(
        "submit",
        "zgui-render-wgpu/src/frame/pass.rs:402",
        Stage::Present,
    ),
    func(
        "font fallback",
        "zgui-text-parley/src/font/resolve.rs:29",
        Stage::Text,
    ),
];

/// A thread of the traced process.
pub struct Thread {
    pub name: &'static str,
    pub detail: &'static str,
    /// How many nesting levels its spans reach, which is how many lanes its track has.
    pub depth: usize,
}

pub const THREADS: [Thread; 4] = [
    Thread {
        name: "Main",
        detail: "zgui-gallery · tid 41022",
        depth: 4,
    },
    Thread {
        name: "Render",
        detail: "zgui-render · tid 41031",
        depth: 3,
    },
    Thread {
        name: "Worker 1",
        detail: "zgui-pool-0 · tid 41034",
        depth: 2,
    },
    Thread {
        name: "Worker 2",
        detail: "zgui-pool-1 · tid 41035",
        depth: 2,
    },
];

/// The process the capture was taken of.
pub const APP: &str = "zgui-gallery";
pub const FILE: &str = "zgui-gallery-2026-10-17T14-32-08.ztrace";
pub const HOST: &str = "Linux 7.1 · Wayland · 144 Hz VRR";

/// The frame budgets the strip draws: a frame at 60 Hz and one at 120 Hz.
pub const BUDGET_60: f64 = 1_000_000.0 / 60.0;
pub const BUDGET_120: f64 = 1_000_000.0 / 120.0;
