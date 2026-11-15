//! Records a believable trace of a zgui app: 300 frames on a 144 Hz variable-refresh display while
//! somebody hovers, scrolls an image grid, switches the theme, drags a sidebar and types.
//!
//! The numbers come from a seeded generator, so every run of the gallery shows the same capture.

use super::capture::{Capture, Frame, Micros, Span};
use super::data::*;

pub const FRAMES: usize = 300;
/// The shortest frame the display allows: 144 Hz.
const FASTEST: Micros = 1_000_000.0 / 144.0;
/// Frames where a thumbnail missed the cache and was decoded on the main thread, and for how long.
const SYNC_DECODES: [(usize, Micros); 3] = [(61, 24_600.0), (62, 12_900.0), (207, 30_800.0)];
/// Frames where a resize observer kept invalidating layout: style and layout ran four times.
const THRASH: [usize; 3] = [134, 135, 136];
/// The frame where the arena swept its old chunks.
const MAJOR_GC: usize = 247;

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Hover,
    Scroll,
    Theme,
    Resize,
    Typing,
}

fn scene(frame: usize) -> Scene {
    match frame {
        0..=39 | 141..=190 => Scene::Hover,
        40..=95 | 191..=232 => Scene::Scroll,
        96..=118 => Scene::Theme,
        119..=140 => Scene::Resize,
        _ => Scene::Typing,
    }
}

/// A xorshift generator: small, fast and the same everywhere.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }

    fn chance(&mut self, p: f64) -> bool {
        self.next() < p
    }
}

/// Opens and closes spans on one thread the way an instrumented program does, with a stack.
struct Recorder<'a> {
    spans: &'a mut Vec<Span>,
    stack: Vec<u32>,
    thread: u8,
    frame: u16,
    at: Micros,
}

impl Recorder<'_> {
    fn open(&mut self, func: FuncId) {
        let id = self.spans.len() as u32;
        self.spans.push(Span {
            start: self.at,
            end: self.at,
            func,
            thread: self.thread,
            depth: self.stack.len() as u8,
            frame: self.frame,
            parent: self.stack.last().copied(),
            self_time: 0.0,
        });
        self.stack.push(id);
        // Opening and closing a span costs a little time of its own.
        self.at += 0.4;
    }

    fn close(&mut self) {
        self.at += 0.3;
        if let Some(id) = self.stack.pop() {
            self.spans[id as usize].end = self.at;
        }
    }

    fn work(&mut self, us: Micros) {
        self.at += us;
    }

    fn leaf(&mut self, func: FuncId, us: Micros) {
        self.open(func);
        self.work(us);
        self.close();
    }
}

pub fn generate() -> Capture {
    let mut rng = Rng(0x2026_1017_1432_0801);
    let mut spans = Vec::with_capacity(8_000);
    let mut frames = Vec::with_capacity(FRAMES);
    let (mut at, mut render_free) = (0.0, 0.0);
    let mut workers = [0.0_f64; 2];
    for index in 0..FRAMES {
        let scene = scene(index);
        let frame = index as u16;
        let mut main = Recorder {
            spans: &mut spans,
            stack: Vec::new(),
            thread: 0,
            frame,
            at,
        };
        let painted = main_frame(&mut main, &mut rng, scene, index);
        let main_end = main.at;

        let start = painted.max(render_free) + rng.between(30.0, 80.0);
        let mut render = Recorder {
            spans: &mut spans,
            stack: Vec::new(),
            thread: 1,
            frame,
            at: start,
        };
        render_frame(&mut render, &mut rng, scene, index);
        render_free = render.at;

        for (worker, free) in workers.iter_mut().enumerate() {
            let mut rec = Recorder {
                spans: &mut spans,
                stack: Vec::new(),
                thread: 2 + worker as u8,
                frame,
                at: free.max(at + rng.between(200.0, 3_000.0)),
            };
            if worker_job(&mut rec, &mut rng, scene) {
                *free = rec.at + rng.between(80.0, 600.0);
            }
        }

        let hiccup = if rng.chance(0.04) {
            rng.between(600.0, 2_400.0)
        } else {
            0.0
        };
        let busy = main_end.max(render_free) - at + rng.between(120.0, 380.0) + hiccup;
        frames.push(Frame {
            start: at,
            end: at + busy.max(FASTEST),
            heaviest: FRAME,
        });
        at += busy.max(FASTEST);
    }
    finish(&mut spans, &mut frames);
    Capture::new(spans, frames)
}

/// One frame of the main thread. Returns when its paint ended, which is when the render thread
/// can start drawing it.
fn main_frame(rec: &mut Recorder<'_>, rng: &mut Rng, scene: Scene, index: usize) -> Micros {
    let mut r = |low: f64, high: f64| rng.between(low, high);
    rec.open(FRAME);
    let flush = match scene {
        Scene::Hover => r(90.0, 220.0),
        Scene::Scroll => r(450.0, 950.0),
        Scene::Theme => r(260.0, 480.0),
        Scene::Resize => r(120.0, 260.0),
        Scene::Typing => r(280.0, 560.0),
    };
    rec.open(FLUSH);
    rec.leaf(EFFECTS, flush * 0.6);
    if matches!(scene, Scene::Scroll | Scene::Typing) {
        rec.work(flush * 0.05);
        rec.leaf(KEYED, flush * 0.28);
    }
    rec.work(flush * 0.07);
    rec.close();

    let cascade = match scene {
        Scene::Hover => r(60.0, 140.0),
        Scene::Scroll => r(180.0, 420.0),
        Scene::Theme => r(1_800.0, 3_200.0),
        Scene::Resize => r(140.0, 260.0),
        Scene::Typing => r(150.0, 320.0),
    };
    style(rec, cascade, r(20.0, 50.0));
    let (flex, texts) = match scene {
        Scene::Hover => (r(80.0, 180.0), 0),
        Scene::Scroll => (r(900.0, 1_900.0), 2),
        Scene::Theme => (r(260.0, 480.0), 1),
        Scene::Resize => (r(1_500.0, 3_000.0), 2),
        Scene::Typing if index.is_multiple_of(9) => (r(2_600.0, 3_800.0), 3),
        Scene::Typing => (r(300.0, 620.0), 1),
    };
    layout(rec, flex, texts, r(25.0, 60.0));
    if THRASH.contains(&index) {
        for _ in 0..3 {
            style(rec, r(500.0, 900.0), r(20.0, 50.0));
            layout(rec, r(2_200.0, 3_400.0), 3, r(25.0, 60.0));
        }
    }

    let display = match scene {
        Scene::Hover => r(100.0, 220.0),
        Scene::Scroll => r(650.0, 1_300.0),
        Scene::Theme => r(700.0, 1_200.0),
        Scene::Resize => r(500.0, 900.0),
        Scene::Typing => r(200.0, 450.0),
    };
    rec.open(PAINT);
    rec.work(r(20.0, 60.0));
    rec.leaf(DISPLAY, display);
    if let Some(&(_, us)) = SYNC_DECODES.iter().find(|(at, _)| *at == index) {
        rec.open(DECODE);
        rec.work(us * 0.04);
        rec.leaf(INFLATE, us * 0.74);
        rec.work(us * 0.2);
        rec.close();
    }
    rec.work(r(15.0, 40.0));
    rec.close();
    let painted = rec.at;

    if index % 29 == 11 {
        rec.leaf(GC, r(600.0, 1_200.0));
    }
    if index == MAJOR_GC {
        rec.leaf(GC, 11_800.0);
    }
    rec.close();
    painted
}

fn style(rec: &mut Recorder<'_>, cascade: Micros, overhead: Micros) {
    rec.open(STYLE);
    rec.work(overhead);
    rec.leaf(CASCADE, cascade);
    rec.work(overhead * 0.5);
    rec.close();
}

/// Layout: one flex pass that shapes `texts` runs of text and breaks lines.
fn layout(rec: &mut Recorder<'_>, flex: Micros, texts: usize, overhead: Micros) {
    rec.open(LAYOUT);
    rec.work(overhead);
    rec.open(FLEX);
    rec.work(flex * 0.4);
    for n in 0..texts {
        rec.leaf(SHAPING, flex * (0.13 + 0.03 * n as f64));
        rec.work(flex * 0.05);
    }
    rec.leaf(LINES, flex * 0.12);
    rec.work(flex * 0.1);
    rec.close();
    rec.work(overhead * 0.6);
    rec.close();
}

/// The render thread draws the frame the main thread just painted and presents it.
fn render_frame(rec: &mut Recorder<'_>, rng: &mut Rng, scene: Scene, index: usize) {
    let raster = match scene {
        Scene::Scroll => rng.between(2_400.0, 4_600.0),
        Scene::Theme => rng.between(3_200.0, 5_200.0),
        Scene::Resize => rng.between(2_200.0, 3_800.0),
        Scene::Typing if index.is_multiple_of(9) => rng.between(2_400.0, 3_600.0),
        Scene::Typing => rng.between(700.0, 1_300.0),
        Scene::Hover if rng.chance(0.12) => rng.between(1_800.0, 3_400.0),
        Scene::Hover => rng.between(500.0, 900.0),
    } + if SYNC_DECODES.iter().any(|(at, _)| *at == index) {
        2_400.0
    } else {
        0.0
    };
    let atlas = match scene {
        Scene::Scroll => rng.chance(0.35),
        Scene::Typing => rng.chance(0.5),
        Scene::Theme => rng.chance(0.2),
        _ => false,
    };
    rec.open(RENDER);
    rec.work(rng.between(30.0, 70.0));
    rec.open(RASTER);
    rec.work(raster * 0.08);
    rec.leaf(ENCODE, raster * 0.55);
    if atlas {
        let us = rng.between(200.0, 700.0);
        rec.leaf(ATLAS, us);
    }
    rec.work(raster * 0.3);
    rec.close();
    rec.open(PRESENT);
    rec.work(rng.between(20.0, 50.0));
    let submit = rng.between(90.0, 240.0);
    rec.leaf(SUBMIT, submit);
    rec.work(rng.between(40.0, 160.0));
    rec.close();
    rec.close();
}

/// Background work: thumbnails decoded while the grid scrolls, and fonts resolved while
/// somebody types. Returns whether the worker picked up a job.
fn worker_job(rec: &mut Recorder<'_>, rng: &mut Rng, scene: Scene) -> bool {
    let decode = match scene {
        Scene::Scroll => 0.55,
        Scene::Resize => 0.08,
        _ => 0.03,
    };
    if rng.chance(decode) {
        rec.open(DECODE);
        rec.work(40.0);
        rec.leaf(INFLATE, rng.between(1_400.0, 3_800.0));
        rec.work(20.0);
        rec.leaf(RESIZE, rng.between(400.0, 1_100.0));
        rec.work(30.0);
        rec.close();
        return true;
    }
    if scene == Scene::Typing && rng.chance(0.08) {
        rec.open(FALLBACK);
        rec.work(rng.between(60.0, 160.0));
        rec.leaf(SHAPING, rng.between(200.0, 600.0));
        rec.close();
        return true;
    }
    false
}

/// Works out every span's self time and each frame's heaviest function.
fn finish(spans: &mut [Span], frames: &mut [Frame]) {
    for span in spans.iter_mut() {
        span.self_time = span.duration();
    }
    for id in 0..spans.len() {
        if let Some(parent) = spans[id].parent {
            let child = spans[id].duration();
            spans[parent as usize].self_time -= child;
        }
    }
    let mut heaviest = vec![(FRAME, 0.0); frames.len()];
    for span in spans.iter().filter(|s| s.thread == 0 && s.func != FRAME) {
        let slot = &mut heaviest[usize::from(span.frame)];
        if span.self_time > slot.1 {
            *slot = (span.func, span.self_time);
        }
    }
    for (frame, (func, _)) in frames.iter_mut().zip(heaviest) {
        frame.heaviest = func;
    }
}
