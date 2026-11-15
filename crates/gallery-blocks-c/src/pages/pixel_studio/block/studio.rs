use zgui::prelude::*;
use zgui::view::{FrameHandle, TimeoutHandle};
use zgui_ui::prelude::*;

use super::camera::Camera;
use super::data;
use super::history::Step;
use super::raster::PxRect;
use super::rgb::Rgb;
use super::selection::Lift;
use super::sprite::{CLEAR, LayerInfo, Sprite};
use super::tool::Tool;

/// What the pointer is doing on the canvas, for the cursor.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Drag {
    Pan,
    Draw,
    Select,
    Move,
}

/// A line or rectangle being dragged out: the pixels it would paint, shown on the active layer
/// until the button comes up.
#[derive(Clone, PartialEq, Debug)]
pub struct Pending {
    pub pixels: Vec<usize>,
    pub ink: u8,
}

/// Everything the editor knows. Every field is a signal, a memo or a stored handle, so `Studio`
/// is `Copy` and reaches every component as one prop. Its methods, in `paint.rs`, `selection.rs`,
/// `layers.rs`, `frames.rs`, `colours.rs`, `history.rs`, `view.rs`, `playback.rs` and
/// `export.rs`, are the only code that changes anything.
#[derive(Copy, Clone)]
pub struct Studio {
    pub sprite: RwSignal<Sprite, LocalStorage>,
    /// Every layer's settings without its pixels, bottom first, so a stroke wakes no layer row.
    pub layers: Memo<Vec<LayerInfo>>,
    /// Whether each layer has anything in each frame, bottom layer first.
    pub filled: Memo<Vec<Vec<bool>>>,
    /// The frames' ids, in playing order.
    pub frames: Memo<Vec<u32>>,
    /// The palette, so a stroke wakes no swatch.
    pub palette: Memo<Vec<Rgb>>,
    /// The frame being edited, as an index.
    pub frame: RwSignal<usize, LocalStorage>,
    /// The layer strokes go to.
    pub layer: RwSignal<u32, LocalStorage>,
    pub tool: RwSignal<Tool, LocalStorage>,
    /// The brush's side, 1 to 4 pixels.
    pub brush: RwSignal<u8, LocalStorage>,
    /// Paints a second stroke mirrored across the canvas's vertical centre line.
    pub mirror: RwSignal<bool, LocalStorage>,
    /// Shows the frames before and after the current one, tinted, under it.
    pub onion: RwSignal<bool, LocalStorage>,
    /// The palette indices the left and right buttons paint with.
    pub primary: RwSignal<u8, LocalStorage>,
    pub secondary: RwSignal<u8, LocalStorage>,
    pub camera: RwSignal<Camera, LocalStorage>,
    /// The canvas area's size in CSS pixels, as it was last laid out.
    pub viewport: Signal<(f64, f64), LocalStorage>,
    /// The sprite pixel under the pointer, while the pointer is over the canvas area.
    pub cursor: RwSignal<Option<(i32, i32)>, LocalStorage>,
    pub selection: RwSignal<Option<PxRect>, LocalStorage>,
    pub pending: RwSignal<Option<Pending>, LocalStorage>,
    pub drag: RwSignal<Option<Drag>, LocalStorage>,
    /// Space is held: a drag pans whatever tool is picked.
    pub spacebar: RwSignal<bool, LocalStorage>,
    /// Alt is held: a press picks a colour whatever tool is picked.
    pub alt: RwSignal<bool, LocalStorage>,
    /// The layer whose name is being edited.
    pub renaming: RwSignal<Option<u32>, LocalStorage>,
    /// Why the last press drew nothing, shown over the canvas for a moment.
    pub notice: RwSignal<String, LocalStorage>,
    pub notice_shown: RwSignal<bool, LocalStorage>,
    pub play: Playback,
    pub(super) history: RwSignal<Vec<Step>, LocalStorage>,
    pub(super) at: RwSignal<usize, LocalStorage>,
    pub(super) lifted: StoredValue<Option<Lift>, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    pub(super) fitted: StoredValue<bool, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    pub(super) notice_timer: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    pub(super) toasts: Option<ToastQueue>,
    pub(super) clipboard: StoredValue<Option<Clipboards>, LocalStorage>,
}

/// The preview window's animation.
#[derive(Copy, Clone)]
pub struct Playback {
    pub playing: RwSignal<bool, LocalStorage>,
    pub fps: RwSignal<f64, LocalStorage>,
    /// The frame the preview shows while it plays.
    pub at: RwSignal<usize, LocalStorage>,
    /// How many screen pixels a sprite pixel takes in the preview: 2 or 4.
    pub scale: RwSignal<u32, LocalStorage>,
    /// Seconds since the shown frame came up.
    pub(super) elapsed: StoredValue<f64, LocalStorage>,
    /// The pending frame callback. Dropping it stops the animation.
    pub(super) handle: StoredValue<Option<FrameHandle>, LocalStorage>,
}

impl Studio {
    /// Call from a component body: it takes the timers, the toaster and the clipboard from
    /// context.
    pub fn new(viewport: Signal<(f64, f64), LocalStorage>) -> Self {
        let start = data::sprite();
        let next = start
            .layers
            .iter()
            .map(|l| l.id)
            .chain(start.frames.iter().copied());
        let next = next.max().unwrap_or(0) + 1;
        let character = start.layers.get(1).map_or(1, |l| l.id);
        let sprite = RwSignal::new_local(start.clone());
        Self {
            layers: Memo::new(move |_| sprite.with(Sprite::info)),
            filled: Memo::new(move |_| {
                sprite.with(|s| {
                    s.layers
                        .iter()
                        .map(|l| {
                            l.cels
                                .iter()
                                .map(|cel| cel.iter().any(|&i| i != CLEAR))
                                .collect()
                        })
                        .collect()
                })
            }),
            frames: Memo::new(move |_| sprite.with(|s| s.frames.clone())),
            palette: Memo::new(move |_| sprite.with(|s| s.palette.clone())),
            sprite,
            frame: RwSignal::new_local(0),
            layer: RwSignal::new_local(character),
            tool: RwSignal::new_local(Tool::Pencil),
            brush: RwSignal::new_local(1),
            mirror: RwSignal::new_local(false),
            onion: RwSignal::new_local(false),
            primary: RwSignal::new_local(8),
            secondary: RwSignal::new_local(25),
            camera: RwSignal::new_local(Camera::default()),
            viewport,
            cursor: RwSignal::new_local(None),
            selection: RwSignal::new_local(None),
            pending: RwSignal::new_local(None),
            drag: RwSignal::new_local(None),
            spacebar: RwSignal::new_local(false),
            alt: RwSignal::new_local(false),
            renaming: RwSignal::new_local(None),
            notice: RwSignal::new_local(String::new()),
            notice_shown: RwSignal::new_local(false),
            play: Playback {
                playing: RwSignal::new_local(false),
                fps: RwSignal::new_local(8.0),
                at: RwSignal::new_local(0),
                scale: RwSignal::new_local(4),
                elapsed: StoredValue::new_local(0.0),
                handle: StoredValue::new_local(None),
            },
            history: RwSignal::new_local(vec![Step::first(start)]),
            at: RwSignal::new_local(0),
            lifted: StoredValue::new_local(None),
            next_id: StoredValue::new_local(next),
            fitted: StoredValue::new_local(false),
            // Listeners have no window scope, so the timers are taken while the body runs.
            timers: StoredValue::new_local(Timers::current()),
            notice_timer: StoredValue::new_local(None),
            toasts: use_toaster(),
            clipboard: StoredValue::new_local(try_use_clipboard()),
        }
    }

    /// The tool a press uses now: Alt turns any tool into the eyedropper while it is held.
    pub fn effective_tool(self) -> Tool {
        if self.alt.get() {
            Tool::Eyedropper
        } else {
            self.tool.get()
        }
    }

    pub(super) fn fresh_id(self) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        id
    }

    /// The frame the preview shows: the playing one, or the one being edited.
    pub fn shown_frame(self) -> usize {
        if self.play.playing.get() {
            // A frame deleted while playing leaves the loop past the end until its next step.
            self.play.at.get() % self.frames.with(Vec::len).max(1)
        } else {
            self.frame.get()
        }
    }

    /// Writes a signal only when the value differs, so its readers wake only for a change.
    pub fn put<T: PartialEq + 'static>(signal: RwSignal<T, LocalStorage>, value: T) {
        if signal.with_untracked(|old| *old != value) {
            signal.set(value);
        }
    }
}
