use std::sync::Arc;

use zgui::prelude::*;
use zgui::view::time::{IntervalHandle, Timers};
use zgui_editor::{Document, EditorHandle};

use super::breakpoints::Breakpoints;
use super::condition::Condition;
use super::console::Console;
use super::expr_eval::{Scope, evaluate};
use super::play::record;
use super::sources::FileId;
use super::trace::{Frame, Stop, Trace, Vars};
use super::value::Typed;
use super::vars::VarTree;
use super::watch::Watch;

/// Why the program is standing still.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    Breakpoint(u32),
    Step,
    Pause,
    Exception,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Running,
    Paused(Reason),
    /// No program: it exited with this code, or the session was stopped.
    Ended(Option<i32>),
}

/// Where a secondary press in the editor landed, for its context menu.
#[derive(Clone, PartialEq, Debug)]
pub struct MenuTarget {
    pub file: FileId,
    pub line: usize,
    pub gutter: bool,
    pub word: Option<String>,
}

/// A debugging session of `calc`: the recorded run and where in it the program stands, the
/// breakpoints, the watches, the console and the views' own state. Every field is a handle, so
/// the session is `Copy`, and its methods (here, in `run.rs` and `evaluate.rs`) are the only code
/// that changes it.
#[derive(Copy, Clone)]
pub struct Session {
    pub trace: StoredValue<Arc<Trace>, LocalStorage>,
    /// The stop the program stands at while paused, and the last one it paused at otherwise.
    pub at: RwSignal<usize, LocalStorage>,
    /// The stop it paused at before, which changed values are measured against.
    pub last: RwSignal<Option<usize>, LocalStorage>,
    /// Counts pauses; a value that changes in two pauses in a row flashes again.
    pub moves: RwSignal<u32, LocalStorage>,
    pub phase: RwSignal<Phase, LocalStorage>,
    /// The selected frame, innermost first.
    pub frame: RwSignal<usize, LocalStorage>,
    /// The file in the editor.
    pub shown: RwSignal<FileId, LocalStorage>,
    /// Where a running program has got to.
    pub(super) cursor: StoredValue<usize, LocalStorage>,
    pub(super) ticker: StoredValue<Option<IntervalHandle>, LocalStorage>,
    /// The window's clock, taken while the block is built: a run started from a listener, such
    /// as a menu item's, must not stop when that listener's scope goes away.
    pub(super) clock: StoredValue<Option<Timers>, LocalStorage>,
    /// Run to Line: where a running program stops even without a breakpoint.
    pub(super) goal: StoredValue<Option<(FileId, usize)>, LocalStorage>,
    pub editors: RwSignal<[Option<EditorHandle>; 4], LocalStorage>,
    pub docs: StoredValue<Vec<Document>, LocalStorage>,
    pub breakpoints: Breakpoints,
    pub console: Console,
    pub watch: Watch,
    pub vars: VarTree,
    pub condition: Condition,
    pub menu: RwSignal<Option<MenuTarget>, LocalStorage>,
    /// The mounted call-stack row of the selected frame, named as the list's active descendant.
    pub stack_row: RwSignal<Option<NodeRef>, LocalStorage>,
}

impl Session {
    pub fn new() -> Self {
        let docs = FileId::ALL
            .iter()
            .map(|f| Document::new(f.source()))
            .collect();
        let session = Self {
            trace: StoredValue::new_local(Arc::new(record())),
            at: RwSignal::new_local(0),
            last: RwSignal::new_local(None),
            moves: RwSignal::new_local(0),
            phase: RwSignal::new_local(Phase::Ended(None)),
            frame: RwSignal::new_local(0),
            shown: RwSignal::new_local(FileId::Main),
            cursor: StoredValue::new_local(0),
            ticker: StoredValue::new_local(None),
            clock: StoredValue::new_local(Timers::current()),
            goal: StoredValue::new_local(None),
            editors: RwSignal::new_local([None, None, None, None]),
            docs: StoredValue::new_local(docs),
            breakpoints: Breakpoints::new(),
            console: Console::new(),
            watch: Watch::new(),
            vars: VarTree::new(),
            condition: Condition::new(),
            menu: RwSignal::new_local(None),
            stack_row: RwSignal::new_local(None),
        };
        session.launch(true);
        session
    }

    pub fn stop_at(self, index: usize) -> Stop {
        self.trace.with_value(|t| t.stops[index].clone())
    }

    /// The stop the views show, tracked.
    pub fn stop(self) -> Stop {
        self.stop_at(self.at.get())
    }

    pub fn paused(self) -> bool {
        matches!(self.phase.get(), Phase::Paused(_))
    }

    pub fn running(self) -> bool {
        self.phase.get() == Phase::Running
    }

    /// Whether there is a program at all, running or paused.
    pub fn live(self) -> bool {
        !matches!(self.phase.get(), Phase::Ended(_))
    }

    /// The selected frame, while there is a program.
    pub fn selected_frame(self) -> Option<Frame> {
        if !self.live() {
            return None;
        }
        let stop = self.stop();
        stop.frames.get(self.frame.get()).cloned()
    }

    /// The locals of the selected frame and the statics, which expressions are evaluated in.
    pub fn scope(self) -> Option<(Vars, Vars)> {
        if !self.paused() {
            return None;
        }
        let stop = self.stop();
        let frame = stop.frames.get(self.frame.get())?;
        Some((frame.locals.clone(), stop.statics.clone()))
    }

    /// Evaluates `src` where the program stands, tracked.
    pub fn eval(self, src: &str) -> Option<Result<Typed, String>> {
        self.scope().map(|(locals, statics)| {
            evaluate(
                src,
                &Scope {
                    locals: &locals,
                    statics: &statics,
                },
            )
        })
    }

    pub fn editor_untracked(self, file: FileId) -> Option<EditorHandle> {
        self.editors.with_untracked(|e| e[file.index()].clone())
    }

    /// Selects a frame: the variables show its locals and the editor its line.
    pub fn select_frame(self, index: usize) {
        let stop = self.stop_at(self.at.get_untracked());
        let Some(frame) = stop.frames.get(index) else {
            return;
        };
        self.frame.set(index);
        if let Some((file, _)) = frame.at {
            self.shown.set(file);
        }
    }

    /// Records whether the mounted call-stack row `node` shows the selected frame.
    pub fn mark_stack_row(self, node: NodeRef, selected: bool) {
        let named = self.stack_row.get_untracked() == Some(node);
        if selected && !named {
            self.stack_row.set(Some(node));
        } else if !selected && named {
            self.stack_row.set(None);
        }
    }
}
