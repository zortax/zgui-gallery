use std::rc::Rc;
use zgui::time::Instant;

use zgui::prelude::*;
use zgui::view::time::{IntervalHandle, TimeoutHandle, Timers};

use super::clock::{NOW, time_of_day};
use super::data::EARLIER;
use super::plan::PlanRow;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Info,
    Success,
    Warning,
    Error,
}

/// Where in a console a message points: the bytes of the document, and the line and column.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    pub tab: u32,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    pub id: u32,
    pub at: String,
    pub level: Level,
    pub text: String,
    pub hint: Option<String>,
    pub place: Option<Place>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Rows(usize, u64),
    Done(u64),
    Failed,
    Cancelled,
}

#[derive(Clone, PartialEq, Debug)]
pub struct HistoryEntry {
    pub id: u32,
    pub at: String,
    pub sql: String,
    pub outcome: Outcome,
}

/// The statement being run: which request it is, which console, and which bytes of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Running {
    pub ticket: u64,
    pub tab: u32,
    pub start: usize,
    pub end: usize,
    pub explain: bool,
}

/// Everything about running statements: the one in flight and everything that came back.
#[derive(Copy, Clone)]
pub struct Runner {
    pub running: RwSignal<Option<Running>, LocalStorage>,
    pub(super) task: StoredValue<Option<Task>, LocalStorage>,
    pub(super) tickets: StoredValue<u64, LocalStorage>,
    pub(super) ticker: StoredValue<Option<IntervalHandle>, LocalStorage>,
    /// The rest of the round trip, once the server has answered.
    pub(super) arrival: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    /// The window's timers, taken where the workbench is built: a listener has none of its own.
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    /// Milliseconds since the statement in flight was sent.
    pub elapsed: RwSignal<u64, LocalStorage>,
    /// Rows and milliseconds of the last result.
    pub summary: RwSignal<Option<(usize, u64)>, LocalStorage>,
    pub messages: RwSignal<Vec<Message>, LocalStorage>,
    /// An error arrived that the Messages tab has not shown yet.
    pub unread: RwSignal<bool, LocalStorage>,
    pub plan: RwSignal<Option<Rc<Vec<PlanRow>>>, LocalStorage>,
    pub history: RwSignal<Vec<HistoryEntry>, LocalStorage>,
    /// Which tab of the results panel shows.
    pub panel: RwSignal<String, LocalStorage>,
    /// Manual commit, and whether statements have run since the last commit.
    pub manual: RwSignal<bool, LocalStorage>,
    pub pending: RwSignal<bool, LocalStorage>,
    pub(super) serial: StoredValue<u32, LocalStorage>,
    born: StoredValue<Instant, LocalStorage>,
    pub messages_port: NodeRef,
}

impl Runner {
    pub fn new() -> Self {
        let history = EARLIER
            .iter()
            .enumerate()
            .map(|(i, (minutes, sql, outcome))| HistoryEntry {
                id: i as u32 + 1,
                at: time_of_day(NOW - minutes * 60),
                sql: (*sql).to_owned(),
                outcome: *outcome,
            })
            .collect::<Vec<_>>();
        Self {
            running: RwSignal::new_local(None),
            task: StoredValue::new_local(None),
            tickets: StoredValue::new_local(0),
            ticker: StoredValue::new_local(None),
            arrival: StoredValue::new_local(None),
            timers: StoredValue::new_local(Timers::current()),
            elapsed: RwSignal::new_local(0),
            summary: RwSignal::new_local(None),
            messages: RwSignal::new_local(Vec::new()),
            unread: RwSignal::new_local(false),
            plan: RwSignal::new_local(None),
            serial: StoredValue::new_local(history.len() as u32 + 1),
            history: RwSignal::new_local(history),
            panel: RwSignal::new_local("results".to_owned()),
            manual: RwSignal::new_local(false),
            pending: RwSignal::new_local(false),
            born: StoredValue::new_local(Instant::now()),
            messages_port: NodeRef::new(),
        }
    }

    /// The wall clock: the database's present, moving on from when the workbench opened.
    pub fn clock(self) -> String {
        time_of_day(NOW + self.born.get_value().elapsed().as_secs() as i64)
    }

    fn serial(self) -> u32 {
        let id = self.serial.get_value();
        self.serial.set_value(id + 1);
        id
    }

    pub fn say(self, level: Level, text: String, hint: Option<String>, place: Option<Place>) {
        let message = Message {
            id: self.serial(),
            at: self.clock(),
            level,
            text,
            hint,
            place,
        };
        self.messages.update(|m| m.push(message));
        if level == Level::Error && self.panel.get_untracked() != "messages" {
            self.unread.set(true);
        }
    }

    pub fn remember(self, sql: &str, outcome: Outcome) {
        let sql = sql.split_whitespace().collect::<Vec<_>>().join(" ");
        let entry = HistoryEntry {
            id: self.serial(),
            at: self.clock(),
            sql,
            outcome,
        };
        self.history.update(|h| h.push(entry));
    }

    pub fn show(self, panel: &str) {
        if panel == "messages" {
            self.unread.set(false);
        }
        self.panel.set(panel.to_owned());
    }

    pub fn is_running(self) -> bool {
        self.running.with(Option::is_some)
    }
}
