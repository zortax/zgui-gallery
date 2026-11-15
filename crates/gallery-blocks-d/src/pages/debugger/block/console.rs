use std::sync::Arc;

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

/// What a line of the debug console is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The program's standard output.
    Out,
    /// The program's standard error.
    Err,
    /// The debugger speaking.
    Info,
    /// An expression typed at the prompt, echoed.
    Input,
    Result,
    Error,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Out => "out",
            Kind::Err => "err",
            Kind::Info => "info",
            Kind::Input => "input",
            Kind::Result => "result",
            Kind::Error => "error",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub id: u32,
    pub kind: Kind,
    pub text: Arc<str>,
}

/// The debug console: what the program printed, what the debugger said, and the prompt with
/// its history.
#[derive(Copy, Clone)]
pub struct Console {
    pub lines: RwSignal<Vec<Line>, LocalStorage>,
    pub draft: RwSignal<String, LocalStorage>,
    history: StoredValue<Vec<String>, LocalStorage>,
    /// Which history entry the prompt shows while Up and Down walk it.
    recall: StoredValue<Option<usize>, LocalStorage>,
    next: StoredValue<u32, LocalStorage>,
    pub port: NodeRef,
    pub input: NodeRef,
}

impl Console {
    pub fn new() -> Self {
        Self {
            lines: RwSignal::new_local(Vec::new()),
            draft: RwSignal::new_local(String::new()),
            history: StoredValue::new_local(Vec::new()),
            recall: StoredValue::new_local(None),
            next: StoredValue::new_local(0),
            port: NodeRef::new(),
            input: NodeRef::new(),
        }
    }

    /// Adds `text`, one console line per line of it, and keeps the newest in view.
    pub fn push(self, kind: Kind, text: &str) {
        let text = text.strip_suffix('\n').unwrap_or(text);
        let mut id = self.next.get_value();
        self.lines.update(|lines| {
            for part in text.split('\n') {
                lines.push(Line {
                    id,
                    kind,
                    text: part.into(),
                });
                id += 1;
            }
        });
        self.next.set_value(id);
        self.stick();
    }

    pub fn clear(self) {
        self.lines.set(Vec::new());
    }

    /// Scrolls to the newest line, after the next layout has placed it.
    pub fn stick(self) {
        let end = Point::new(DevicePx(0.0), DevicePx(1.0e9));
        self.port
            .scroll_to(ScrollTarget::Offset(end), ScrollBehavior::Instant);
    }

    /// Takes the prompt's text into the history and empties the prompt.
    pub fn take(self) -> Option<String> {
        let src = self.draft.get_untracked().trim().to_owned();
        if src.is_empty() {
            return None;
        }
        self.history.update_value(|h| {
            if h.last() != Some(&src) {
                h.push(src.clone());
            }
        });
        self.recall.set_value(None);
        self.draft.set(String::new());
        Some(src)
    }

    /// Up and Down at the prompt: older and newer entries of the history.
    pub fn recall(self, older: bool) {
        let len = self.history.with_value(Vec::len);
        if len == 0 {
            return;
        }
        let at = match (self.recall.get_value(), older) {
            (None, true) => Some(len - 1),
            (None, false) => None,
            (Some(i), true) => Some(i.saturating_sub(1)),
            (Some(i), false) if i + 1 < len => Some(i + 1),
            (Some(_), false) => None,
        };
        self.recall.set_value(at);
        let text = at
            .and_then(|i| self.history.with_value(|h| h.get(i).cloned()))
            .unwrap_or_default();
        self.input.set_value(&text);
        self.draft.set(text);
    }
}
