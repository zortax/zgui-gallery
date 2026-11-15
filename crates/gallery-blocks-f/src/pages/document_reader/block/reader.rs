use std::collections::HashMap;
use std::rc::Rc;

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::{Memo, RenderEffect};

use super::active_item::ActiveItem;
use super::annotation::{Annotation, Ink, Spot};
use super::data;
use super::geometry::{Layout, Rect, Zoom, scale_of};
use super::model::{Doc, TextId};
use super::search::Search;
use super::seed;

/// What a press on a page does.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tool {
    /// Drags the pages around.
    Hand,
    /// Drags across lines of text to highlight them.
    Highlight,
    /// Pins a note where the page is pressed.
    Note,
}

impl Tool {
    pub fn key(self) -> &'static str {
        match self {
            Tool::Hand => "hand",
            Tool::Highlight => "highlight",
            Tool::Note => "note",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "highlight" => Tool::Highlight,
            "note" => Tool::Note,
            _ => Tool::Hand,
        }
    }
}

/// The panel the sidebar shows.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Thumbnails,
    Outline,
    Annotations,
}

impl Side {
    pub fn key(self) -> &'static str {
        match self {
            Side::Thumbnails => "thumbnails",
            Side::Outline => "outline",
            Side::Annotations => "annotations",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "outline" => Side::Outline,
            "annotations" => Side::Annotations,
            _ => Side::Thumbnails,
        }
    }
}

/// The open document and everything the reader is doing with it. Every field is a handle, so
/// `Reader` is `Copy` and travels into every listener. Its methods (here, in `zoom.rs`,
/// `navigate.rs`, `annotate.rs` and `search.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Reader {
    pub doc: StoredValue<Rc<Doc>, LocalStorage>,
    pub zoom: RwSignal<Zoom, LocalStorage>,
    /// Quarter turns clockwise, 0 to 3.
    pub turn: RwSignal<u8, LocalStorage>,
    pub tool: RwSignal<Tool, LocalStorage>,
    pub ink: RwSignal<Ink, LocalStorage>,
    pub sidebar: RwSignal<bool, LocalStorage>,
    pub side: RwSignal<Side, LocalStorage>,
    /// The scroll region the pages are in, and what it last measured.
    pub port: NodeRef,
    pub view: Signal<ScrollPosition, LocalStorage>,
    pub layout: Memo<Layout>,
    /// The page being read, from where the view is scrolled.
    pub page: Memo<usize>,
    pub annotations: RwSignal<Vec<Annotation>, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    /// The note whose editor is open, and the box over its pin the editor is anchored to.
    pub editing: RwSignal<Option<u32>, LocalStorage>,
    pub note_anchor: NodeRef,
    /// The highlight being drawn: its page and the two ends so far.
    pub live: RwSignal<Option<(usize, Spot, Spot)>, LocalStorage>,
    /// Where each run of text is on its page, in points. Pages never reflow, so a run is
    /// measured once, on the first frame, at whatever zoom.
    pub rects: RwSignal<HashMap<TextId, Rect>, LocalStorage>,
    pub search: Search,
    /// The page shown full screen, while presenting.
    pub presenting: RwSignal<Option<usize>, LocalStorage>,
    /// Bumped by every zoom of the wheel, so the readout over the pages shows for a moment.
    pub zoom_flash: RwSignal<u32, LocalStorage>,
    /// The sidebar lists, and the row each names to a screen reader while it keeps the focus.
    pub thumbs: NodeRef,
    pub thumb_item: ActiveItem,
    pub outline_item: ActiveItem,
    pub note_item: ActiveItem,
    /// The outline row the keys are on.
    pub outline_cursor: RwSignal<usize, LocalStorage>,
    pub(super) nodes: StoredValue<HashMap<TextId, NodeRef>, LocalStorage>,
    pub(super) sheets: StoredValue<HashMap<usize, NodeRef>, LocalStorage>,
    /// A scroll asked for that no frame has carried out yet, and the last one a frame reported.
    pub(super) pending: StoredValue<Option<(f32, f32)>, LocalStorage>,
    pub(super) seen: StoredValue<Option<(f32, f32)>, LocalStorage>,
    /// The point of the view the next change of zoom keeps still, and the layout last shown.
    pub(super) anchor: StoredValue<Option<(f32, f32)>, LocalStorage>,
    pub(super) shown: StoredValue<Option<Layout>, LocalStorage>,
    pub(super) press: StoredValue<Option<super::gesture::Press>, LocalStorage>,
    pub(super) seeds: StoredValue<Vec<seed::Seed>, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
}

impl Reader {
    pub fn new() -> Self {
        let doc = StoredValue::new_local(Rc::new(data::paper()));
        let pages = doc.with_value(|d| d.page_count());
        let port = NodeRef::new();
        let view = port.observe_scroll();
        let zoom = RwSignal::new_local(Zoom::FitWidth);
        let turn = RwSignal::new_local(0_u8);
        let layout = Memo::new(move |_| {
            let at = view.get();
            let px = port.scale();
            let size = (at.scrollport.width.0 / px, at.scrollport.height.0 / px);
            let turn = turn.get();
            Layout {
                scale: scale_of(zoom.get(), turn, size),
                turn,
                port: size,
                pages,
            }
        });
        let page = Memo::new(move |_| {
            let y = view.get().offset.y.0 / port.scale();
            layout.with(|l| l.page_at(y))
        });
        let (annotations, seeds) = seed::annotations();
        let next_id = annotations.len() as u32 + seeds.len() as u32 + 1;
        let reader = Self {
            doc,
            zoom,
            turn,
            tool: RwSignal::new_local(Tool::Hand),
            ink: RwSignal::new_local(Ink::Yellow),
            sidebar: RwSignal::new_local(true),
            side: RwSignal::new_local(Side::Thumbnails),
            port,
            view,
            layout,
            page,
            annotations: RwSignal::new_local(annotations),
            selected: RwSignal::new_local(None),
            editing: RwSignal::new_local(None),
            note_anchor: NodeRef::new(),
            live: RwSignal::new_local(None),
            rects: RwSignal::new_local(HashMap::new()),
            search: Search::new(doc),
            presenting: RwSignal::new_local(None),
            zoom_flash: RwSignal::new_local(0),
            thumbs: NodeRef::new(),
            thumb_item: ActiveItem::new(),
            outline_item: ActiveItem::new(),
            note_item: ActiveItem::new(),
            outline_cursor: RwSignal::new_local(0),
            nodes: StoredValue::new_local(HashMap::new()),
            sheets: StoredValue::new_local(HashMap::new()),
            pending: StoredValue::new_local(None),
            seen: StoredValue::new_local(None),
            anchor: StoredValue::new_local(None),
            shown: StoredValue::new_local(None),
            press: StoredValue::new_local(None),
            seeds: StoredValue::new_local(seeds),
            next_id: StoredValue::new_local(next_id),
        };
        reader.follow_zoom();
        reader.measure_once_shown();
        reader
    }

    pub fn doc(self) -> Rc<Doc> {
        self.doc.get_value()
    }

    pub fn page_count(self) -> usize {
        self.doc.with_value(|d| d.page_count())
    }

    // ---- scrolling -------------------------------------------------------------------------

    /// Where the view is scrolled to, in CSS pixels: the scroll last asked for if no frame has
    /// carried it out yet, otherwise the one the region last reported.
    pub fn offset(self) -> (f32, f32) {
        self.pending
            .get_value()
            .or_else(|| self.seen.get_value())
            .unwrap_or_else(|| {
                let at = self.view.get_untracked().offset;
                let px = self.port.scale();
                (at.x.0 / px, at.y.0 / px)
            })
    }

    /// Scrolls the view to an offset, kept inside what can be scrolled.
    pub fn scroll_to(self, at: (f32, f32)) {
        let at = self.layout.get_untracked().clamp(at);
        self.pending.set_value(Some(at));
        let px = self.port.scale();
        let to = Point::new(DevicePx(at.0 * px), DevicePx(at.1 * px));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }

    /// Hears the region's own report of where it is scrolled.
    pub fn scrolled(self, x: f32, y: f32) {
        self.pending.set_value(None);
        self.seen.set_value(Some((x, y)));
    }

    /// Keeps the document still across a change of zoom or rotation: the point of the view the
    /// change was anchored at (the pointer, for the wheel) shows the same spot of the same page
    /// afterwards. A change of the view's size refits the pages and keeps its top still.
    fn follow_zoom(self) {
        let effect = RenderEffect::new(move |_| {
            let now = self.layout.get();
            let was = self.shown.get_value();
            self.shown.set_value(Some(now));
            let Some(was) = was else { return };
            if (was.scale - now.scale).abs() < 1e-4 && was.turn == now.turn {
                return;
            }
            // What was on screen: the old zoom and turn, in the view as it is now.
            let before = Layout {
                port: now.port,
                ..was
            };
            let at = self.anchor.get_value().unwrap_or((now.port.0 / 2.0, 0.0));
            self.anchor.set_value(None);
            let (x, y) = self.offset();
            let (page, spot) = before.to_page((x + at.0, y + at.1));
            let (x, y) = now.to_content(page, spot);
            self.scroll_to((x - at.0, y - at.1));
        });
        on_cleanup_local(move || drop(effect));
    }

    // ---- measuring -------------------------------------------------------------------------

    /// Records the element of a run of text on a page in the view.
    pub fn register_text(self, id: TextId, node: NodeRef) {
        self.nodes.update_value(|nodes| {
            nodes.insert(id, node);
        });
    }

    pub fn register_sheet(self, page: usize, node: NodeRef) {
        self.sheets.update_value(|sheets| {
            sheets.insert(page, node);
        });
    }

    /// Measures every run of text once the view has its first layout.
    fn measure_once_shown(self) {
        let effect = RenderEffect::new(move |_| {
            let shown = self.view.get().scrollport.width.0 > 0.0;
            if shown && self.rects.with_untracked(HashMap::is_empty) {
                self.measure();
            }
        });
        on_cleanup_local(move || drop(effect));
    }

    /// Where every registered run is on its page, from the last frame: its box in the window,
    /// taken back through its sheet's zoom and rotation.
    pub fn measure(self) {
        let turn = self.turn.get_untracked();
        let mut found = HashMap::new();
        self.doc.with_value(|doc| {
            self.sheets.with_value(|sheets| {
                self.nodes.with_value(|nodes| {
                    for (id, node) in nodes {
                        let Some(sheet) = sheets.get(&doc.text(*id).page) else {
                            continue;
                        };
                        if let (Some(paper), Some(text)) =
                            (sheet.window_bounds(), node.window_bounds())
                        {
                            found.insert(*id, super::geometry::rect_in(turn, paper, text));
                        }
                    }
                });
            });
        });
        if found.is_empty() {
            return;
        }
        self.rects.set(found);
        self.plant_seeds();
    }

    pub fn rect(self, id: TextId) -> Option<Rect> {
        self.rects.with_untracked(|r| r.get(&id).copied())
    }

    pub(super) fn next_id(self) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        id
    }
}

/// A `data-` attribute that is there while `on` holds, for the style sheet to select with
/// `[data-…]`.
pub fn flag(on: bool) -> Option<String> {
    on.then(|| "true".to_owned())
}
