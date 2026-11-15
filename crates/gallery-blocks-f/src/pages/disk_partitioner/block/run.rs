use zgui::prelude::*;
use zgui::view::time::IntervalHandle;

/// What kind of line the details log shows.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum LineKind {
    /// An operation's heading.
    Op,
    /// One step of it.
    Step,
    /// The command the step runs.
    Command,
    /// The closing line.
    Done,
}

#[derive(Clone, PartialEq, Debug)]
pub struct LogLine {
    pub id: u32,
    pub kind: LineKind,
    pub text: String,
}

/// One step of an operation: what it says, the command it runs, and how long it takes here.
#[derive(Clone, Debug)]
pub struct Step {
    pub text: String,
    pub command: Option<String>,
    pub ms: u64,
}

/// One operation as Apply carries it out.
#[derive(Clone, Debug)]
pub struct Planned {
    pub title: String,
    pub steps: Vec<Step>,
}

impl Planned {
    pub fn ms(&self) -> u64 {
        self.steps.iter().map(|s| s.ms).sum()
    }
}

/// Apply in progress: which operation and step it is on, how far along each bar is, the clock
/// and the log. The plan, the clock and the ticking timer are kept here, in the block's state,
/// so they outlive the confirmation that started them.
#[derive(Copy, Clone)]
pub struct Run {
    pub open: RwSignal<bool, LocalStorage>,
    pub total: RwSignal<usize, LocalStorage>,
    /// The operation being carried out, from 0.
    pub index: RwSignal<usize, LocalStorage>,
    pub current: RwSignal<String, LocalStorage>,
    pub step: RwSignal<String, LocalStorage>,
    /// Percentages for the operation's bar and the overall one.
    pub op_progress: RwSignal<f64, LocalStorage>,
    pub overall: RwSignal<f64, LocalStorage>,
    pub elapsed: RwSignal<u64, LocalStorage>,
    pub done: RwSignal<bool, LocalStorage>,
    pub log: RwSignal<Vec<LogLine>, LocalStorage>,
    pub log_port: NodeRef,
    pub(super) plan: StoredValue<Vec<Planned>, LocalStorage>,
    /// How many steps have written their lines.
    pub(super) written: StoredValue<usize, LocalStorage>,
    /// Milliseconds since the run started.
    pub(super) clock: StoredValue<u64, LocalStorage>,
    pub(super) ticker: StoredValue<Option<IntervalHandle>, LocalStorage>,
}

impl Run {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new_local(false),
            total: RwSignal::new_local(0),
            index: RwSignal::new_local(0),
            current: RwSignal::new_local(String::new()),
            step: RwSignal::new_local(String::new()),
            op_progress: RwSignal::new_local(0.0),
            overall: RwSignal::new_local(0.0),
            elapsed: RwSignal::new_local(0),
            done: RwSignal::new_local(false),
            log: RwSignal::new_local(Vec::new()),
            log_port: NodeRef::new(),
            plan: StoredValue::new_local(Vec::new()),
            written: StoredValue::new_local(0),
            clock: StoredValue::new_local(0),
            ticker: StoredValue::new_local(None),
        }
    }
}
