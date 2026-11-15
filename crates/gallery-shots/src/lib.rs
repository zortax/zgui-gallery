//! Renders gallery pages offscreen and writes each frame to a PNG, with no window and no compositor.
//!
//! Every page crate has a `shots` example that calls [`main`] with its own pages, so a page can be
//! reviewed while other crates of the workspace do not build:
//!
//! ```text
//! cargo run --release -p gallery-components-a --example shots -- --out button.png --page button \
//!     --theme brutalist --scheme light --size 1480x940 --act click:.example__toggle --act wait:400
//! ```
//!
//! Actions run in order after the first frame settles:
//!
//! | Action | Meaning |
//! |---|---|
//! | `click:.class` | scroll the first box with that class into view, then press and release in its centre |
//! | `click:X,Y` | press and release at a point, in CSS pixels |
//! | `click:.class#N`, `click:.scope .class` | the Nth match, or the first match inside a scope |
//! | `rclick:.class` | the same with the secondary button |
//! | `dclick:.class` | two presses and releases in a row: a double click |
//! | `click:ctrl+.class` | any pointer action with `ctrl+`, `shift+` or `alt+` before its target holds those modifiers |
//! | `hover:.class` | move the pointer to the centre of the first box with that class |
//! | `drag:A>B` | press at A, move in twelve steps to B and release there; A and B are targets or points, B may be `+DX,DY` relative to A |
//! | `press:T`, `move:T`, `release:T` | the three parts of a drag, for a frame in the middle of one (`move` takes twelve steps from the last pointer position) |
//! | `key:ctrl+k` | press and release a key, with `ctrl`, `shift` and `alt` modifiers; named keys: `enter`, `escape`, `tab`, `space`, arrows (`up`…), `home`, `end`, `pageup`, `pagedown`, `delete`, `backspace`, `f1`–`f12`, and bare `ctrl`, `shift`, `alt`, `super`, `meta` (with `keydown:`/`keyup:` to hold them) |
//! | `type:text` | press one character key per character |
//! | `scroll:DY` or `scroll:DY@X,Y` | a wheel event of DY pixels, at the window centre or a point |
//! | `keydown:K`, `keyup:K` | press or release a key and hold it across the following actions (`keydown:space`) |
//! | `scroll:ctrl+DY@T` | a wheel event with modifiers held |
//! | `wait:MS` | let time pass |
//! | `print:.class` | print the box of the target |
//! | `mark:.class` | remember the box of the target |
//! | `stable:.class` | fail the run if the box moved or resized by more than half a pixel since its `mark` |
//!
//! `mark:.a@.b` and `stable:.a@.b` measure `.a` relative to the top-left corner of `.b`, so a page
//! that scrolls between the two does not count as a shift. A failed `stable` prints `SHIFT` with
//! both boxes; the PNG is still written and the process then exits with status 1.
//!
//! `--extra-css CSS` appends rules to the application sheet (use `:root:root { .. }` to beat the
//! theme). `--list` prints every page slug and exits. `--open-code true` opens every example's code panel. Each example also carries the classes
//! `example-<title-slug>` and, on its code toggle, `example__toggle-<title-slug>`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use gallery_kit::nav::PageEntry;
use gallery_shell::{GalleryProps, Startup};
use zgui::geom::{CssPx, DevicePx, Point, Size};
use zgui::platform::{Surface, SurfaceEvent};
use zgui::prelude::*;
use zgui::render::{RenderTarget, Renderer};
use zgui::runtime::{AppError, Runtime};
use zgui::vocab::{KeyEvent, KeyState, PointerAction, PointerEvent, Timestamp};
use zgui_platform_headless::Harness;
use zgui_render_wgpu::{Builder, Pixels, WgpuRenderer, wgpu};
use zgui_ui_tokens::ColorScheme;

/// The last frame drawn.
type Last = Arc<Mutex<Option<Pixels>>>;

/// The real renderer, reading every frame back.
struct Recording {
    renderer: WgpuRenderer,
    last: Last,
}

impl Renderer for Recording {
    fn capabilities(&self) -> zgui::render::RenderCapabilities {
        self.renderer.capabilities()
    }

    fn configure(&mut self, target: RenderTarget) {
        Renderer::configure(&mut self.renderer, target);
    }

    fn target(&self) -> Option<RenderTarget> {
        self.renderer.target()
    }

    fn draw(
        &mut self,
        scene: &zgui::scene::Scene,
        damage: &zgui::bits::DamageSet,
    ) -> zgui::render::FrameOutcome {
        let outcome = self.renderer.draw(scene, damage);
        *self.last.lock().unwrap() = self.renderer.read_presented();
        outcome
    }

    fn register_external(
        &mut self,
        texture: zgui::render::ExternalTexture,
    ) -> zgui::render::TextureHandle {
        self.renderer.register_external(texture)
    }

    fn release_external(&mut self, handle: zgui::render::TextureHandle) {
        self.renderer.release_external(handle);
    }

    fn memory(&self) -> zgui::render::MemoryReport {
        self.renderer.memory()
    }

    fn texture_sink(&mut self) -> &mut dyn zgui::atlas::TextureSink {
        self.renderer.texture_sink()
    }

    // Surfaces find the GPU through this, so a page with a `SurfaceHandle` draws in shots too.
    fn as_any_mut(&mut self) -> Option<&mut dyn core::any::Any> {
        self.renderer.as_any_mut()
    }
}

struct Options {
    out: String,
    startup: Startup,
    width: f32,
    height: f32,
    actions: Vec<String>,
    extra_css: String,
}

fn parse() -> Options {
    let mut options = Options {
        out: "shot.png".to_owned(),
        startup: Startup::default(),
        width: gallery_shell::WIDTH,
        height: gallery_shell::HEIGHT,
        actions: Vec::new(),
        extra_css: String::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .unwrap_or_else(|| panic!("{flag} needs a value"));
        match flag.as_str() {
            "--out" => options.out = value,
            "--page" => options.startup.page = value,
            "--theme" => options.startup.theme = value,
            "--scheme" => {
                options.startup.scheme = match value.as_str() {
                    "light" => ColorScheme::Light,
                    _ => ColorScheme::Dark,
                };
            }
            "--size" => {
                let (w, h) = value.split_once('x').expect("--size is WxH");
                options.width = w.parse().unwrap();
                options.height = h.parse().unwrap();
            }
            "--act" => options.actions.push(value),
            "--extra-css" => options.extra_css.push_str(&value),
            "--open-code" => {
                if value == "true" {
                    // SAFETY: set before any thread is started.
                    unsafe { std::env::set_var("GALLERY_OPEN_CODE", "1") };
                }
            }
            other => panic!("unknown flag {other}"),
        }
    }
    options
}

/// Parses the command line, renders one page and writes the PNG.
///
/// # Panics
///
/// Panics on a malformed command line, an unknown action target or a missing graphics device.
pub fn main(pages: fn() -> Vec<PageEntry>) {
    if matches!(std::env::args().nth(1).as_deref(), Some("--help" | "-h")) {
        println!(
            "usage: shots [--list] --out FILE --page SLUG [--theme ID] [--scheme light|dark] \
             [--size WxH] [--open-code true] [--act ACTION]...\n\
             actions: click:.class[#N] | click:\".scope .class\" | click:X,Y | dclick:T | rclick:T | hover:.class | \
             key:ctrl+k | type:text | scroll:DY[@.class] | wait:MS | print:.class | \
             mark:.class[@.anchor] | stable:.class[@.anchor] | drag:A>B | press:T | move:T | \
             release:T"
        );
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--list") {
        for page in pages() {
            println!("{}", page.slug);
        }
        return;
    }
    let options = parse();
    // A slug this binary does not know would silently show the start page instead.
    let known = pages();
    let asked = std::env::args().any(|arg| arg == "--page");
    assert!(
        !asked || known.iter().any(|page| page.slug == options.startup.page),
        "this shots binary has no page {:?} (it is built from one crate's pages; use --list)",
        options.startup.page
    );
    let last: Last = Arc::new(Mutex::new(None));
    let factory = {
        let last = Arc::clone(&last);
        move |_surface: &Arc<dyn Surface>,
              target: RenderTarget|
              -> Result<Box<dyn Renderer>, AppError> {
            let mut renderer = Builder::new()
                .offscreen(target, wgpu::TextureFormat::Bgra8Unorm, false)
                .map_err(AppError::GpuUnavailable)?;
            zgui_render_vector_vello::attach(&mut renderer, target.size);
            Ok(Box::new(Recording {
                renderer,
                last: Arc::clone(&last),
            }))
        }
    };

    let startup = options.startup.clone();
    let mut app = app()
        .with_title("shots")
        .with_size(options.width, options.height)
        .with_fonts(gallery_kit::theme::gallery_fonts())
        .with_renderer(Box::new(factory));
    for sheet in gallery_shell::SHEETS {
        app = app.with_stylesheet(*sheet);
    }
    app = app.with_stylesheet(options.extra_css.clone());
    let runtime = app
        .into_handler(move || view! { Gallery(startup = startup.clone(), pages = gallery_shell::order(pages())) })
        .expect("the runtime installs")
        .into_runtime();

    let mut harness = Harness::new(runtime);
    harness.deliver_to_first(SurfaceEvent::Resized(Size::new(
        DevicePx(options.width),
        DevicePx(options.height),
    )));
    settle(&mut harness, 900);

    let mut probes = Probes::default();
    for action in &options.actions {
        run(&mut harness, action, &options, &mut probes);
    }
    settle(&mut harness, 500);

    let pixels = last.lock().unwrap().take().expect("a frame was drawn");
    write_png(&options.out, &pixels);
    println!("wrote {}", options.out);
    if probes.shifted {
        std::process::exit(1);
    }
}

/// The boxes remembered by `mark`, whether a `stable` failed, and where the pointer last was.
struct Probes {
    marks: std::collections::HashMap<String, [f32; 4]>,
    shifted: bool,
    pointer: Point<CssPx, zgui::geom::Css>,
}

impl Default for Probes {
    fn default() -> Self {
        Self {
            marks: std::collections::HashMap::new(),
            shifted: false,
            pointer: Point::new(CssPx(0.0), CssPx(0.0)),
        }
    }
}

/// A drag target: a target as [`point`] reads it, or `+DX,DY` (also `-DX,…`) relative to `from`.
fn relative_point(
    harness: &Harness<Runtime>,
    target: &str,
    from: Point<CssPx, zgui::geom::Css>,
) -> Point<CssPx, zgui::geom::Css> {
    if target.is_empty() {
        return from;
    }
    if let Some(rest) = target
        .strip_prefix('+')
        .or_else(|| target.starts_with('-').then_some(target))
    {
        let (dx, dy) = rest.split_once(',').expect("a relative point is +DX,DY");
        return Point::new(
            CssPx(from.x.0 + dx.parse::<f32>().unwrap()),
            CssPx(from.y.0 + dy.parse::<f32>().unwrap()),
        );
    }
    point(harness, target)
}

/// Moves the pointer from `from` to `to` in twelve steps, a frame apart.
fn glide(
    harness: &mut Harness<Runtime>,
    from: Point<CssPx, zgui::geom::Css>,
    to: Point<CssPx, zgui::geom::Css>,
) {
    for step in 1..=12 {
        let t = step as f32 / 12.0;
        let at = Point::new(
            CssPx(from.x.0 + (to.x.0 - from.x.0) * t),
            CssPx(from.y.0 + (to.y.0 - from.y.0) * t),
        );
        pointer(harness, at, &[PointerAction::Moved]);
    }
}

/// The box `x, y, w, h` of a `mark`/`stable` target: `.a`, or `.a@.b` for `.a` relative to `.b`.
fn probe_box(harness: &Harness<Runtime>, target: &str) -> [f32; 4] {
    let (target, anchor) = target
        .split_once('@')
        .map_or((target, None), |(target, anchor)| (target, Some(anchor)));
    let rect = find_box(harness, target);
    let (ax, ay) = anchor.map_or((0.0, 0.0), |anchor| {
        let anchor = find_box(harness, anchor);
        (anchor.origin.x.0, anchor.origin.y.0)
    });
    [
        rect.origin.x.0 - ax,
        rect.origin.y.0 - ay,
        rect.size.width.0,
        rect.size.height.0,
    ]
}

/// Pumps the loop until a turn draws nothing, up to `turns`. Unlike `Harness::settle` it does not
/// panic when the page keeps animating (a `request_frame` loop, a meter, a drag that scrolls).
fn calm(harness: &mut Harness<Runtime>, turns: u32) {
    for _ in 0..turns {
        if harness.pump() == 0 {
            return;
        }
    }
}

fn settle(harness: &mut Harness<Runtime>, ms: u64) {
    calm(harness, 64);
    harness.run_for(Duration::from_millis(ms), Duration::from_millis(16));
    calm(harness, 64);
}

/// The box a target names: `.class`, `.class#N` (the Nth match, from 1), or `.scope .class` (the
/// first match inside the first box with the scope class).
fn find_box(
    harness: &Harness<Runtime>,
    target: &str,
) -> zgui::geom::Rect<DevicePx, zgui::geom::Device> {
    let window = &harness.app().windows()[0];
    let boxes = |class: &str| {
        window
            .nodes_with_class(class)
            .into_iter()
            .filter_map(|node| zgui::view::ViewHost::window_box(window.host().as_ref(), node))
            .collect::<Vec<_>>()
    };
    let (scope, last) = match target.rsplit_once(' ') {
        Some((scope, last)) => (Some(scope.trim().trim_start_matches('.')), last),
        None => (None, target),
    };
    let last = last.trim_start_matches('.');
    let (class, nth) = match last.split_once('#') {
        Some((class, nth)) => (class, nth.parse::<usize>().expect("#N is a number").max(1)),
        None => (last, 1),
    };
    let mut found = boxes(class);
    if let Some(scope) = scope {
        let outer = *boxes(scope)
            .first()
            .unwrap_or_else(|| panic!("no box with class {scope}"));
        found.retain(|rect| {
            let x = rect.origin.x.0 + rect.size.width.0 / 2.0;
            let y = rect.origin.y.0 + rect.size.height.0 / 2.0;
            x >= outer.origin.x.0
                && x <= outer.origin.x.0 + outer.size.width.0
                && y >= outer.origin.y.0
                && y <= outer.origin.y.0 + outer.size.height.0
        });
    }
    *found
        .get(nth - 1)
        .unwrap_or_else(|| panic!("no box for {target}"))
}

fn centre_of(harness: &Harness<Runtime>, target: &str) -> Point<CssPx, zgui::geom::Css> {
    let rect = find_box(harness, target);
    Point::new(
        CssPx(rect.origin.x.0 + rect.size.width.0 / 2.0),
        CssPx(rect.origin.y.0 + rect.size.height.0 / 2.0),
    )
}

/// Scrolls the page until the first box with `class` is inside the window, with a wheel over the
/// page host's left padding. Gives up after a few tries, so a target in a fixed place is left alone.
fn reveal(harness: &mut Harness<Runtime>, class: &str, options: &Options) {
    for _ in 0..8 {
        let at = centre_of(harness, class);
        let margin = 80.0;
        if at.y.0 >= margin && at.y.0 <= options.height - margin {
            return;
        }
        let dy = at.y.0 - options.height / 2.0;
        // Wheel over the page's left padding, beside the content, so that no scroll region
        // inside the page takes the wheel instead of the page itself.
        let page = find_box(harness, ".page-host");
        let host = Point::new(
            CssPx(page.origin.x.0 + 12.0),
            CssPx(page.origin.y.0 + page.size.height.0 / 2.0),
        );
        harness.deliver_to_first(SurfaceEvent::Wheel {
            event: zgui::vocab::WheelEvent {
                delta: ScrollDelta::Pixels(zgui::geom::Size::new(CssPx(0.0), CssPx(dy))),
                phase: zgui::vocab::ScrollPhase::Discrete,
                position: host,
                id: zgui::vocab::PointerId::MOUSE,
                kind: zgui::vocab::PointerKind::Mouse,
            },
            modifiers: Modifiers::NONE,
            timestamp: Timestamp::ORIGIN,
        });
        settle(harness, 120);
        settle_in_place(harness, class);
    }
}

/// Settles until the first box with `class` stops moving, so a press does not land on a page
/// that still glides.
fn settle_in_place(harness: &mut Harness<Runtime>, class: &str) {
    let mut last = centre_of(harness, class);
    for _ in 0..30 {
        settle(harness, 60);
        let now = centre_of(harness, class);
        if (now.x.0 - last.x.0).abs() < 0.5 && (now.y.0 - last.y.0).abs() < 0.5 {
            return;
        }
        last = now;
    }
}

fn point(harness: &Harness<Runtime>, target: &str) -> Point<CssPx, zgui::geom::Css> {
    if target.starts_with('.') {
        return centre_of(harness, target);
    }
    let (x, y) = target.split_once(',').expect("a point is X,Y");
    Point::new(CssPx(x.parse().unwrap()), CssPx(y.parse().unwrap()))
}

fn pointer(
    harness: &mut Harness<Runtime>,
    at: Point<CssPx, zgui::geom::Css>,
    actions: &[PointerAction],
) {
    for action in actions {
        let mut event = PointerEvent::mouse(at);
        if matches!(action, PointerAction::Pressed | PointerAction::Released) {
            event.button = Some(PointerButton::Primary);
        }
        harness.deliver_to_first(SurfaceEvent::Pointer {
            action: *action,
            event,
            modifiers: HELD.with(std::cell::Cell::get),
            timestamp: Timestamp::ORIGIN,
        });
        calm(harness, 16);
    }
}

thread_local! {
    /// The modifiers held during a pointer action (`click:ctrl+.class`).
    static HELD: std::cell::Cell<Modifiers> = const { std::cell::Cell::new(Modifiers::NONE) };
}

/// Presses or releases the keys of held modifiers, as a keyboard does around a modified click.
fn modifier_keys(harness: &mut Harness<Runtime>, held: Modifiers, state: KeyState) {
    let keys = [
        (Modifiers::CONTROL, NamedKey::Control),
        (Modifiers::SHIFT, NamedKey::Shift),
        (Modifiers::ALT, NamedKey::Alt),
    ];
    for (modifier, key) in keys {
        if held.contains(modifier) {
            harness.deliver_to_first(SurfaceEvent::Key {
                state,
                event: KeyEvent::named(key, PhysicalKey::Unidentified(0)),
                modifiers: if state == KeyState::Pressed {
                    held
                } else {
                    Modifiers::NONE
                },
                timestamp: Timestamp::ORIGIN,
            });
            calm(harness, 16);
        }
    }
}

/// Splits leading `ctrl+`, `shift+` and `alt+` off a pointer action's target.
fn held_modifiers(arg: &str) -> (Modifiers, &str) {
    let mut modifiers = Modifiers::NONE;
    let mut rest = arg;
    loop {
        if let Some(r) = rest.strip_prefix("ctrl+") {
            modifiers |= Modifiers::CONTROL;
            rest = r;
        } else if let Some(r) = rest.strip_prefix("shift+") {
            modifiers |= Modifiers::SHIFT;
            rest = r;
        } else if let Some(r) = rest.strip_prefix("alt+") {
            modifiers |= Modifiers::ALT;
            rest = r;
        } else {
            return (modifiers, rest);
        }
    }
}

fn pointer_with(harness: &mut Harness<Runtime>, event: PointerEvent, actions: &[PointerAction]) {
    for action in actions {
        harness.deliver_to_first(SurfaceEvent::Pointer {
            action: *action,
            event,
            modifiers: HELD.with(std::cell::Cell::get),
            timestamp: Timestamp::ORIGIN,
        });
        calm(harness, 16);
    }
}

/// Presses and releases the key for one character, with no modifiers (so `+` is a plus sign).
fn text_key(harness: &mut Harness<Runtime>, c: char) {
    let event = KeyEvent::character(c.to_string());
    for state in [KeyState::Pressed, KeyState::Released] {
        harness.deliver_to_first(SurfaceEvent::Key {
            state,
            event: event.clone(),
            modifiers: Modifiers::NONE,
            timestamp: Timestamp::ORIGIN,
        });
        calm(harness, 16);
    }
}

/// The modifiers and the key event a chord such as `ctrl+shift+z` names.
fn chord_event(chord: &str) -> (Modifiers, KeyEvent) {
    let mut modifiers = Modifiers::NONE;
    let mut name = chord;
    for part in chord.split('+') {
        match part {
            "ctrl" => modifiers |= Modifiers::CONTROL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "alt" => modifiers |= Modifiers::ALT,
            other => name = other,
        }
    }
    let event = match name {
        "enter" => KeyEvent::named(NamedKey::Enter, PhysicalKey::Unidentified(0)),
        "escape" => KeyEvent::named(NamedKey::Escape, PhysicalKey::Unidentified(0)),
        "tab" => KeyEvent::named(NamedKey::Tab, PhysicalKey::Unidentified(0)),
        "down" => KeyEvent::named(NamedKey::ArrowDown, PhysicalKey::Unidentified(0)),
        "up" => KeyEvent::named(NamedKey::ArrowUp, PhysicalKey::Unidentified(0)),
        "left" => KeyEvent::named(NamedKey::ArrowLeft, PhysicalKey::Unidentified(0)),
        "right" => KeyEvent::named(NamedKey::ArrowRight, PhysicalKey::Unidentified(0)),
        "space" => KeyEvent::named(NamedKey::Space, PhysicalKey::Unidentified(0)),
        "f2" => KeyEvent::named(NamedKey::F2, PhysicalKey::Unidentified(0)),
        "delete" => KeyEvent::named(NamedKey::Delete, PhysicalKey::Unidentified(0)),
        "backspace" => KeyEvent::named(NamedKey::Backspace, PhysicalKey::Unidentified(0)),
        "ctrl" => KeyEvent::named(NamedKey::Control, PhysicalKey::Unidentified(0)),
        "shift" => KeyEvent::named(NamedKey::Shift, PhysicalKey::Unidentified(0)),
        "alt" => KeyEvent::named(NamedKey::Alt, PhysicalKey::Unidentified(0)),
        "super" => KeyEvent::named(NamedKey::Super, PhysicalKey::Unidentified(0)),
        "meta" => KeyEvent::named(NamedKey::Meta, PhysicalKey::Unidentified(0)),
        "home" => KeyEvent::named(NamedKey::Home, PhysicalKey::Unidentified(0)),
        "end" => KeyEvent::named(NamedKey::End, PhysicalKey::Unidentified(0)),
        "pageup" => KeyEvent::named(NamedKey::PageUp, PhysicalKey::Unidentified(0)),
        "pagedown" => KeyEvent::named(NamedKey::PageDown, PhysicalKey::Unidentified(0)),
        "f1" | "f3" | "f4" | "f5" | "f6" | "f7" | "f8" | "f9" | "f10" | "f11" | "f12" => {
            let n: usize = name[1..].parse().unwrap();
            let keys = [
                NamedKey::F1,
                NamedKey::F2,
                NamedKey::F3,
                NamedKey::F4,
                NamedKey::F5,
                NamedKey::F6,
                NamedKey::F7,
                NamedKey::F8,
                NamedKey::F9,
                NamedKey::F10,
                NamedKey::F11,
                NamedKey::F12,
            ];
            KeyEvent::named(keys[n - 1], PhysicalKey::Unidentified(0))
        }
        text => KeyEvent::character(text.to_owned()),
    };
    (modifiers, event)
}

fn key(harness: &mut Harness<Runtime>, chord: &str) {
    let (modifiers, event) = chord_event(chord);
    harness.deliver_to_first(SurfaceEvent::ModifiersChanged(modifiers));
    for state in [KeyState::Pressed, KeyState::Released] {
        harness.deliver_to_first(SurfaceEvent::Key {
            state,
            event: event.clone(),
            modifiers,
            timestamp: Timestamp::ORIGIN,
        });
        calm(harness, 16);
    }
    harness.deliver_to_first(SurfaceEvent::ModifiersChanged(Modifiers::NONE));
}

/// Presses (`down`) or releases a key and leaves it there, for a key held during other actions
/// (`keydown:space`, a drag, `keyup:space`).
fn key_edge(harness: &mut Harness<Runtime>, chord: &str, down: bool) {
    let (modifiers, event) = chord_event(chord);
    harness.deliver_to_first(SurfaceEvent::Key {
        state: if down {
            KeyState::Pressed
        } else {
            KeyState::Released
        },
        event,
        modifiers,
        timestamp: Timestamp::ORIGIN,
    });
    calm(harness, 16);
}

fn run(harness: &mut Harness<Runtime>, action: &str, options: &Options, probes: &mut Probes) {
    let (verb, arg) = action.split_once(':').unwrap_or((action, ""));
    let pointing = matches!(
        verb,
        "click" | "dclick" | "rclick" | "hover" | "drag" | "press" | "move" | "release" | "scroll"
    );
    let (held, arg) = if pointing {
        held_modifiers(arg)
    } else {
        (Modifiers::NONE, arg)
    };
    if held != Modifiers::NONE {
        modifier_keys(harness, held, KeyState::Pressed);
        harness.deliver_to_first(SurfaceEvent::ModifiersChanged(held));
        HELD.with(|cell| cell.set(held));
    }
    match verb {
        "click" => {
            if arg.starts_with('.') {
                reveal(harness, arg, options);
            }
            let at = point(harness, arg);
            pointer(
                harness,
                at,
                &[
                    PointerAction::Moved,
                    PointerAction::Pressed,
                    PointerAction::Released,
                ],
            );
            probes.pointer = at;
        }
        "dclick" => {
            if arg.starts_with('.') {
                reveal(harness, arg, options);
            }
            let at = point(harness, arg);
            pointer(
                harness,
                at,
                &[
                    PointerAction::Moved,
                    PointerAction::Pressed,
                    PointerAction::Released,
                    PointerAction::Pressed,
                    PointerAction::Released,
                ],
            );
            probes.pointer = at;
        }
        "rclick" => {
            if arg.starts_with('.') {
                reveal(harness, arg, options);
            }
            let at = point(harness, arg);
            let mut event = PointerEvent::mouse(at);
            event.button = Some(PointerButton::Secondary);
            event.primary = false;
            pointer_with(
                harness,
                event,
                &[
                    PointerAction::Moved,
                    PointerAction::Pressed,
                    PointerAction::Released,
                ],
            );
        }
        "hover" => {
            let at = point(harness, arg);
            pointer(harness, at, &[PointerAction::Moved]);
            probes.pointer = at;
        }
        "drag" => {
            let (from, to) = arg.split_once('>').expect("a drag is A>B");
            let from = point(harness, from);
            let to = relative_point(harness, to, from);
            pointer(
                harness,
                from,
                &[PointerAction::Moved, PointerAction::Pressed],
            );
            glide(harness, from, to);
            pointer(harness, to, &[PointerAction::Released]);
            probes.pointer = to;
        }
        "press" => {
            let at = point(harness, arg);
            pointer(harness, at, &[PointerAction::Moved, PointerAction::Pressed]);
            probes.pointer = at;
        }
        "move" => {
            let to = relative_point(harness, arg, probes.pointer);
            glide(harness, probes.pointer, to);
            probes.pointer = to;
        }
        "release" => {
            let at = relative_point(harness, arg, probes.pointer);
            pointer(
                harness,
                at,
                &[PointerAction::Moved, PointerAction::Released],
            );
            probes.pointer = at;
        }
        "key" => key(harness, arg),
        "keydown" => key_edge(harness, arg, true),
        "keyup" => key_edge(harness, arg, false),
        "type" => {
            for c in arg.chars() {
                text_key(harness, c);
            }
        }
        "scroll" => {
            let (dy, at) = arg
                .split_once('@')
                .map_or((arg, None), |(dy, at)| (dy, Some(at)));
            let at = at.map_or_else(
                || Point::new(CssPx(options.width / 2.0), CssPx(options.height / 2.0)),
                |at| point(harness, at),
            );
            harness.deliver_to_first(SurfaceEvent::Wheel {
                event: zgui::vocab::WheelEvent {
                    delta: ScrollDelta::Pixels(zgui::geom::Size::new(
                        CssPx(0.0),
                        CssPx(dy.parse().unwrap()),
                    )),
                    phase: zgui::vocab::ScrollPhase::Discrete,
                    position: at,
                    id: zgui::vocab::PointerId::MOUSE,
                    kind: zgui::vocab::PointerKind::Mouse,
                },
                modifiers: HELD.with(std::cell::Cell::get),
                timestamp: Timestamp::ORIGIN,
            });
            calm(harness, 16);
        }
        "wait" => settle(harness, arg.parse().unwrap()),
        "print" => {
            let rect = find_box(harness, arg);
            println!(
                "{arg}: x={} y={} w={} h={}",
                rect.origin.x.0, rect.origin.y.0, rect.size.width.0, rect.size.height.0
            );
        }
        "mark" => {
            let rect = probe_box(harness, arg);
            probes.marks.insert(arg.to_owned(), rect);
        }
        "stable" => {
            let before = *probes
                .marks
                .get(arg)
                .unwrap_or_else(|| panic!("stable:{arg} without a mark:{arg}"));
            let after = probe_box(harness, arg);
            if before.iter().zip(after).any(|(a, b)| (a - b).abs() > 0.5) {
                println!("SHIFT {arg}: {before:?} -> {after:?}");
                probes.shifted = true;
            } else {
                println!("stable {arg}");
            }
        }
        other => panic!("unknown action {other}"),
    }
    if held != Modifiers::NONE {
        HELD.with(|cell| cell.set(Modifiers::NONE));
        harness.deliver_to_first(SurfaceEvent::ModifiersChanged(Modifiers::NONE));
        modifier_keys(harness, held, KeyState::Released);
    }
    calm(harness, 32);
}

fn write_png(path: &str, pixels: &Pixels) {
    let size = pixels.size();
    let mut rgba = pixels.bytes().to_vec();
    if pixels.is_bgra() {
        for px in rgba.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
        }
    }
    let file = std::fs::File::create(path).expect("the output file opens");
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        size.width as u32,
        size.height as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&rgba)
        .unwrap();
}
