use zgui::prelude::*;

use super::console::Kind;
use super::session::{Phase, Session};
use super::value::Tone;

/// What a watch shows for its expression.
#[derive(Clone, PartialEq, Debug)]
pub enum Shown {
    Value {
        text: String,
        ty: String,
        tone: Tone,
    },
    Error(String),
    /// No paused program to evaluate in.
    Unavailable,
}

impl Session {
    /// A watch expression's value where the program stands. Tracked.
    pub fn watch_value(self, expr: &str) -> Shown {
        if expr.trim().is_empty() {
            return Shown::Unavailable;
        }
        match self.eval(expr) {
            Some(Ok(value)) => Shown::Value {
                text: value.summary(),
                ty: value.ty.to_string(),
                tone: value.tone(),
            },
            Some(Err(error)) => Shown::Error(error),
            None => Shown::Unavailable,
        }
    }

    /// Enter at the console's prompt: the expression is echoed, then its value or its error.
    pub fn submit(self) {
        let Some(src) = self.console.take() else {
            return;
        };
        self.console.push(Kind::Input, &format!("› {src}"));
        match self.eval(&src) {
            Some(Ok(value)) => self.console.push(Kind::Result, &value.summary()),
            Some(Err(error)) => self.console.push(Kind::Error, &format!("error: {error}")),
            None => {
                let why = match self.phase.get_untracked() {
                    Phase::Running => "the program is running; pause it to evaluate",
                    _ => "there is no program to evaluate in; press F5 to start one",
                };
                self.console.push(Kind::Error, why);
            }
        }
    }
}
