use zgui::prelude::*;

use super::data::{self, PHOTOS, Photo};
use super::edit::{Crop, Edit};
use super::history::History;
use super::look::Look;
use super::marks::Marks;
use super::modes::{Aspect, Zoom};
use super::param::Param;
use super::placement::{Placement, place};

/// Everything the developer knows. Every field is a signal handle, so `Darkroom` is `Copy`;
/// its methods are the only code that changes an edit, a mark or the history.
#[derive(Copy, Clone)]
pub struct Darkroom {
    /// The photo in the viewer, as an index into [`PHOTOS`].
    pub current: RwSignal<usize, LocalStorage>,
    /// Each photo's settings as they are now, including a drag in progress.
    pub edits: RwSignal<Vec<Edit>, LocalStorage>,
    /// Each photo's recorded steps.
    pub(super) histories: RwSignal<Vec<History>, LocalStorage>,
    pub marks: RwSignal<Vec<Marks>, LocalStorage>,
    pub zoom: RwSignal<Zoom, LocalStorage>,
    /// Whether the viewer shows the original beside the edit.
    pub compare: RwSignal<bool, LocalStorage>,
    /// Where the before/after divider sits, as a fraction of the frame's width.
    pub split: RwSignal<f64, LocalStorage>,
    pub cropping: RwSignal<bool, LocalStorage>,
    pub aspect: RwSignal<Aspect, LocalStorage>,
    /// At 100%, the point of the photo the view is centred on, as fractions of the crop.
    pub focus: RwSignal<(f64, f64), LocalStorage>,
    /// The tonal zone of the histogram under the pointer, which is also what dragging there
    /// changes.
    pub zone: RwSignal<Option<Param>, LocalStorage>,
    /// The viewer's size in CSS pixels, as measured.
    pub viewport: Signal<(f64, f64), LocalStorage>,
    /// Where the photo sits in the viewer.
    pub placement: Memo<Placement>,
    /// How the current photo's settings are drawn.
    pub look: Memo<Look>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
}

impl Darkroom {
    /// `viewport` is the viewer's measured size, which the photo's placement follows.
    pub fn new(viewport: Signal<(f64, f64), LocalStorage>) -> Self {
        let mut next_id = 0;
        let mut edits = Vec::new();
        let mut histories = Vec::new();
        for (index, photo) in PHOTOS.iter().enumerate() {
            let history = History::replay(photo, data::earlier_steps(index), &mut next_id);
            edits.push(history.edit());
            histories.push(history);
        }
        let current = RwSignal::new_local(0);
        let edits = RwSignal::new_local(edits);
        let zoom = RwSignal::new_local(Zoom::Fit);
        let cropping = RwSignal::new_local(false);
        let focus = RwSignal::new_local((0.5, 0.5));
        let edit = move || {
            let at = current.get();
            edits.with(|edits| edits[at])
        };
        // While cropping, the whole photo is shown, so the crop can be drawn over it.
        let placement = Memo::new(move |_| {
            let crop = if cropping.get() {
                Crop::FULL
            } else {
                edit().crop
            };
            place(viewport.get(), crop, zoom.get(), focus.get())
        });
        let look = Memo::new(move |_| Look::of(&edit(), &PHOTOS[current.get()]));
        Self {
            current,
            edits,
            histories: RwSignal::new_local(histories),
            marks: RwSignal::new_local(data::marks()),
            zoom,
            compare: RwSignal::new_local(false),
            split: RwSignal::new_local(0.5),
            cropping,
            aspect: RwSignal::new_local(Aspect::Free),
            focus,
            zone: RwSignal::new_local(None),
            viewport,
            placement,
            look,
            next_id: StoredValue::new_local(next_id),
        }
    }

    pub fn photo(self) -> &'static Photo {
        &PHOTOS[self.current.get()]
    }

    pub fn edit(self) -> Edit {
        let at = self.current.get();
        self.edits.with(|edits| edits[at])
    }

    pub fn edit_untracked(self) -> Edit {
        let at = self.current.get_untracked();
        self.edits.with_untracked(|edits| edits[at])
    }

    pub fn value(self, param: Param) -> f64 {
        self.edit().get(param)
    }

    pub fn default_value(self, param: Param) -> f64 {
        param.default_for(self.photo())
    }

    pub fn marks_of(self, photo: usize) -> Marks {
        self.marks.with(|marks| marks[photo])
    }
}
