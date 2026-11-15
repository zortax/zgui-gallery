use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::channel::Channel;
use super::color::Oklch;
use super::data::{self, Swatch};
use super::paint::{Format, Paint};

/// Everything the lab knows. Every field is a signal handle, so `Lab` is `Copy`, and its
/// methods are the only code that changes the colour, the library or the history.
#[derive(Copy, Clone)]
pub struct Lab {
    /// The colour being edited.
    pub paint: RwSignal<Paint, LocalStorage>,
    /// The OKLCH colour last asked for. Its chroma may be more than sRGB can show, and it is
    /// kept so that dragging lightness out of gamut and back gives the chroma back.
    pub(super) intent: RwSignal<Option<Oklch>, LocalStorage>,
    /// The hue OKLCH shows for a grey, which has none of its own.
    pub(super) grey_hue: RwSignal<f64, LocalStorage>,
    /// How the library and the status line write colours.
    pub format: RwSignal<Format, LocalStorage>,
    pub library: RwSignal<Vec<Swatch>, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    pub renaming: RwSignal<Option<u32>, LocalStorage>,
    pub recent: RwSignal<Vec<Paint>, LocalStorage>,
    /// The background the contrast checker measures against.
    pub background: RwSignal<Paint, LocalStorage>,
    /// The colour under the pointer on the plane.
    pub hover: RwSignal<Option<Paint>, LocalStorage>,
    pub(super) history: RwSignal<Vec<Paint>, LocalStorage>,
    pub(super) at: RwSignal<usize, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    pub(super) toasts: Option<ToastQueue>,
    pub(super) clipboard: StoredValue<Option<Clipboards>, LocalStorage>,
}

impl Lab {
    /// Call from a component body: it takes the toaster and the clipboard from context.
    pub fn new() -> Self {
        let library = data::library();
        let start = library[0].paint;
        Self {
            paint: RwSignal::new_local(start),
            intent: RwSignal::new_local(None),
            grey_hue: RwSignal::new_local(start.rgb().to_oklch().h),
            format: RwSignal::new_local(Format::Hex),
            next_id: StoredValue::new_local(library.len() as u32 + 1),
            selected: RwSignal::new_local(Some(library[0].id)),
            background: RwSignal::new_local(library[14].paint),
            library: RwSignal::new_local(library),
            renaming: RwSignal::new_local(None),
            recent: RwSignal::new_local(data::recent()),
            hover: RwSignal::new_local(None),
            history: RwSignal::new_local(vec![start]),
            at: RwSignal::new_local(0),
            toasts: use_toaster(),
            clipboard: StoredValue::new_local(try_use_clipboard()),
        }
    }

    /// The colour in OKLCH, with the hue it was given while it has none of its own.
    pub fn ok(self) -> Oklch {
        resolve(self.paint.get(), self.intent.get(), self.grey_hue.get())
    }

    pub(super) fn ok_untracked(self) -> Oklch {
        resolve(
            self.paint.get_untracked(),
            self.intent.get_untracked(),
            self.grey_hue.get_untracked(),
        )
    }

    /// The chroma asked for and the chroma sRGB allowed, when the two differ.
    pub fn clipped(self) -> Option<(f64, f64)> {
        let intent = self.intent.get()?;
        let actual = self.ok().c;
        (intent.c > actual + 0.001).then_some((intent.c, actual))
    }

    pub fn channel(self, channel: Channel) -> f64 {
        channel.read(self.paint.get(), self.ok())
    }
}

/// The OKLCH of `paint`. The hue asked for wins while it still describes the colour, and a grey
/// keeps the hue it had before it lost its chroma.
fn resolve(paint: Paint, intent: Option<Oklch>, grey_hue: f64) -> Oklch {
    let mut ok = paint.rgb().to_oklch();
    match intent {
        Some(intent) if Paint::new(intent.to_rgb(), paint.alpha).same(paint) => ok.h = intent.h,
        _ if ok.c < 0.002 => ok.h = grey_hue,
        _ => {}
    }
    ok
}
