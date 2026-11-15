use zgui::prelude::*;
use zgui::view::time::TimeoutHandle;
use zgui_ui::prelude::Binding;

use super::calc::{Answer, evaluate};
use super::clips::{Clip, ClipFilter, ClipLayout, arrange_clips};
use super::data::START_TIME;
use super::emoji_data::EMOJIS;
use super::emoji_layout::{EmojiLayout, arrange_emoji};
use super::results::{ROWS, RootLayout, arrange, row};

pub use super::kinds::{Current, Hud, Mode, RootPick, Surface, Toast};

/// The launcher's state. Every field is a signal handle, a memo or a node handle, so
/// `Runner` is `Copy`; its methods, here and in `navigation.rs`, `run.rs` and `history.rs`,
/// are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Runner {
    pub open: RwSignal<bool, LocalStorage>,
    pub mode: RwSignal<Mode, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    pub root_pick: RwSignal<Option<RootPick>, LocalStorage>,
    pub emoji_pick: RwSignal<Option<usize>, LocalStorage>,
    pub clip_pick: RwSignal<Option<u32>, LocalStorage>,
    /// The skin tone, by index into `TONES`.
    pub tone: RwSignal<usize, LocalStorage>,
    pub clips: RwSignal<Vec<Clip>, LocalStorage>,
    pub clip_filter: RwSignal<ClipFilter, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    /// Favourite entries and the ones opened since the desktop appeared, by entry index.
    pub favourites: RwSignal<Vec<usize>, LocalStorage>,
    pub launched: RwSignal<Vec<usize>, LocalStorage>,
    pub dnd: RwSignal<bool, LocalStorage>,
    pub surface: RwSignal<Option<Surface>, LocalStorage>,
    pub toast: RwSignal<Option<Toast>, LocalStorage>,
    pub(super) toast_timer: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    pub hud: RwSignal<Option<Hud>, LocalStorage>,
    /// The desktop's clipboard, which Copy and Paste write to.
    pub(super) clipboard: StoredValue<Option<Clipboards>, LocalStorage>,
    /// The time of day, in seconds since midnight.
    pub now: RwSignal<u32, LocalStorage>,
    pub layout: Memo<RootLayout>,
    pub emoji_layout: Memo<EmojiLayout>,
    pub clip_layout: Memo<ClipLayout>,
    /// The calculator's answer to the root search, or why a calculation has none.
    pub answer: Memo<Option<Answer>>,
    pub problem: Memo<Option<String>>,
    pub current: Memo<Current>,
    /// The block's root, which holds the focus while the window is away, and the search field.
    pub root: NodeRef,
    pub field: NodeRef,
    /// The three scrolling lists, which follow the selection.
    pub root_scroll: NodeRef,
    pub emoji_scroll: NodeRef,
    pub clip_scroll: NodeRef,
    /// The answer, the rows, the emoji cells and the clips, so the field can name the
    /// selected one as its active descendant.
    pub answer_node: NodeRef,
    pub row_nodes: StoredValue<Vec<NodeRef>, LocalStorage>,
    pub cell_nodes: StoredValue<Vec<NodeRef>, LocalStorage>,
    pub clip_nodes: StoredValue<Vec<(u32, NodeRef)>, LocalStorage>,
}

impl Runner {
    pub fn new() -> Self {
        let mode = RwSignal::new_local(Mode::Root);
        let query = RwSignal::new_local(String::new());
        let clips = RwSignal::new_local(Clip::seeds());
        let clip_filter = RwSignal::new_local(ClipFilter::All);
        // Each list is laid out from the query only while its mode is the one showing, so a
        // list that is away keeps its full contents for when it comes back.
        let typed = move |m: Mode| {
            if mode.get() == m {
                query.get()
            } else {
                String::new()
            }
        };
        let layout = Memo::new(move |_| arrange(&typed(Mode::Root)));
        let emoji_layout = Memo::new(move |_| arrange_emoji(&typed(Mode::Emoji)));
        let clip_layout = Memo::new(move |_| {
            clips.with(|c| arrange_clips(c, clip_filter.get(), &typed(Mode::Clipboard)))
        });
        let worked = Memo::new(move |_| evaluate(&typed(Mode::Root)));
        let answer = Memo::new(move |_| worked.get().and_then(Result::ok));
        let problem = Memo::new(move |_| worked.get().and_then(Result::err));
        let root_pick = RwSignal::new_local(Some(RootPick::Row(0)));
        let emoji_pick = RwSignal::new_local(Some(0));
        let clip_pick = RwSignal::new_local(clips.with_untracked(|c| c.first().map(|c| c.id)));
        let current = Memo::new(move |_| match mode.get() {
            Mode::Root => match root_pick.get() {
                Some(RootPick::Answer) => answer.get().map_or(Current::Nothing, Current::Answer),
                Some(RootPick::Row(r)) => Current::Entry(row(r).1),
                None => Current::Nothing,
            },
            Mode::Emoji => emoji_pick.get().map_or(Current::Nothing, Current::Emoji),
            Mode::Clipboard => clip_pick
                .get()
                .and_then(|id| clips.with(|c| c.iter().find(|c| c.id == id).cloned()))
                .map_or(Current::Nothing, Current::Clip),
        });
        Self {
            open: RwSignal::new_local(true),
            mode,
            query,
            root_pick,
            emoji_pick,
            clip_pick,
            tone: RwSignal::new_local(0),
            next_id: StoredValue::new_local(clips.with_untracked(Vec::len) as u32 + 1),
            clips,
            clip_filter,
            favourites: RwSignal::new_local(vec![3]),
            launched: RwSignal::new_local(Vec::new()),
            dnd: RwSignal::new_local(false),
            surface: RwSignal::new_local(None),
            toast: RwSignal::new_local(None),
            toast_timer: StoredValue::new_local(None),
            hud: RwSignal::new_local(None),
            clipboard: StoredValue::new_local(try_use_clipboard()),
            now: RwSignal::new_local(START_TIME),
            layout,
            emoji_layout,
            clip_layout,
            answer,
            problem,
            current,
            root: NodeRef::new(),
            field: NodeRef::new(),
            root_scroll: NodeRef::new(),
            emoji_scroll: NodeRef::new(),
            clip_scroll: NodeRef::new(),
            answer_node: NodeRef::new(),
            row_nodes: StoredValue::new_local((0..ROWS).map(|_| NodeRef::new()).collect()),
            cell_nodes: StoredValue::new_local(EMOJIS.iter().map(|_| NodeRef::new()).collect()),
            clip_nodes: StoredValue::new_local(Vec::new()),
        }
    }

    /// One second passes on the panel's clock.
    pub fn tick(self) {
        self.now.update(|now| *now = (*now + 1) % 86_400);
    }

    /// The element of whatever is selected, for the field's `active_descendant`.
    pub fn active_node(self) -> Option<NodeRef> {
        match self.mode.get() {
            Mode::Root => match self.root_pick.get()? {
                RootPick::Answer => Some(self.answer_node),
                RootPick::Row(r) => self.row_nodes.with_value(|n| n.get(r).copied()),
            },
            Mode::Emoji => self
                .emoji_pick
                .get()
                .and_then(|i| self.cell_nodes.with_value(|n| n.get(i).copied())),
            Mode::Clipboard => {
                let id = self.clip_pick.get()?;
                self.clip_nodes
                    .with_value(|n| n.iter().find(|(i, _)| *i == id).map(|(_, n)| *n))
            }
        }
    }

    /// Brings the window up, with the caret in the search field.
    pub fn show(self) {
        self.open.set(true);
        self.field.focus();
    }

    /// Sends the window away with whatever popover it had. The block's root takes the focus,
    /// so the keys that bring the window back still arrive.
    pub fn hide(self) {
        self.surface.set(None);
        self.open.set(false);
        self.root.focus();
    }

    pub fn toggle(self) {
        if self.open.get_untracked() {
            self.hide();
        } else {
            self.show();
        }
    }

    /// What the field writes. A colon typed into an empty root search switches to the emoji,
    /// with whatever followed it as their search.
    pub fn type_query(self, text: String) {
        if self.mode.get_untracked() == Mode::Root
            && let Some(rest) = text.strip_prefix(':')
        {
            self.enter(Mode::Emoji);
            self.query.set(rest.to_owned());
        } else {
            self.query.set(text);
        }
        self.select_first();
    }

    /// Switches mode, with an empty search and the first item selected.
    pub fn enter(self, mode: Mode) {
        self.surface.set(None);
        self.mode.set(mode);
        self.query.set(String::new());
        self.select_first();
    }

    /// One level back for Escape: the search text, then the mode, then the window.
    pub fn escape(self) {
        if !self.query.with_untracked(String::is_empty) {
            self.type_query(String::new());
        } else if self.mode.get_untracked() != Mode::Root {
            self.enter(Mode::Root);
        } else {
            self.hide();
        }
    }

    /// Backspace in an empty search leaves a mode, as Escape does.
    pub fn backspace_empty(self) -> bool {
        let leave =
            self.query.with_untracked(String::is_empty) && self.mode.get_untracked() != Mode::Root;
        if leave {
            self.enter(Mode::Root);
        }
        leave
    }

    /// Opens or closes one of the popovers, through a binding the popover can write to.
    pub fn surface_open(self, surface: Surface) -> Binding<bool> {
        Binding::controlled(
            Signal::derive_local(move || self.surface.get() == Some(surface)),
            move |open: bool| {
                if open {
                    self.surface.set(Some(surface));
                } else if self.surface.get_untracked() == Some(surface) {
                    self.surface.set(None);
                    self.field.focus();
                }
            },
        )
    }

    /// Ctrl+K: opens the actions panel for the selected item, or closes it.
    pub fn toggle_actions(self) {
        if self.surface.get_untracked() == Some(Surface::Actions) {
            self.surface.set(None);
            self.field.focus();
        } else if self.current.get_untracked() != Current::Nothing {
            self.surface.set(Some(Surface::Actions));
        }
    }

    pub fn is_favourite(self, entry: usize) -> bool {
        self.favourites.with(|f| f.contains(&entry))
    }

    pub(super) fn next_id(self) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        id
    }
}
