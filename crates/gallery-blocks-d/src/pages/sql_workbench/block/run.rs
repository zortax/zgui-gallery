use zgui::time::{Duration, Instant};

use zgui::prelude::*;
use zgui_editor::Decoration;

use super::execute::execute;
use super::lexer::{statement_at, trimmed};
use super::runner::{Level, Outcome, Running};
use super::workbench::Workbench;

/// Running statements: what is sent, the wait, and cancelling it.
impl Workbench {
    /// Runs the selection, or the statement around the caret, of the active console.
    pub fn run(self, explain: bool) {
        let Some(editor) = self.queries.active_editor() else {
            return;
        };
        let (text, selection) = editor.query(|s| (s.rope().to_string(), s.selections().primary()));
        let range = if selection.is_caret() {
            statement_at(&text, selection.head)
        } else {
            trimmed(&text, selection.range())
        };
        match range {
            Some(range) => {
                let tab = self.queries.active.get_untracked();
                self.run_text(tab, &text[range.clone()], range.start, explain);
            }
            None => self.runner.say(
                Level::Info,
                "Nothing to run: the console is empty.".into(),
                None,
                None,
            ),
        }
    }

    /// Sends `sql`, which starts at byte `start` of console `tab`, to the server.
    ///
    /// The server is a worker thread: `blocking` executes the statement there and the UI task
    /// awaiting it resumes on the UI thread. The rest of the round trip — the rows on their way
    /// back — is a timeout on the window's clock. Either half can be cancelled: the task while
    /// the server works, the timeout while the rows travel. The previous result stays in the
    /// grid, dimmed, until this one replaces it.
    pub fn run_text(self, tab: u32, sql: &str, start: usize, explain: bool) {
        let runner = self.runner;
        if runner.running.get_untracked().is_some() {
            return;
        }
        let ticket = runner.tickets.get_value() + 1;
        runner.tickets.set_value(ticket);
        runner.running.set(Some(Running {
            ticket,
            tab,
            start,
            end: start + sql.len(),
            explain,
        }));
        self.mark_running(tab, Some(start..start + sql.len()));

        runner.elapsed.set(0);
        let timers = runner.timers.get_value();
        let ticker = timers.as_ref().map(|t| {
            t.set_interval(Duration::from_millis(100), move || {
                runner.elapsed.update(|ms| *ms += 100)
            })
        });
        runner.ticker.set_value(ticker);

        let sql = sql.to_owned();
        let task = spawn_local(async move {
            let statement = sql.clone();
            let (executed, took) = blocking(move || {
                let sent = Instant::now();
                (execute(&statement, explain), sent.elapsed())
            })
            .await;
            // A cancelled or superseded request is not this one any more.
            if runner.tickets.get_value() != ticket {
                return;
            }
            let rest = Duration::from_millis(executed.latency_ms).saturating_sub(took);
            let arrive = move || {
                if runner.tickets.get_value() == ticket {
                    self.settle();
                    self.apply(executed, &sql, tab, start, explain);
                }
            };
            match timers {
                Some(timers) => runner
                    .arrival
                    .set_value(Some(timers.set_timeout(rest, arrive))),
                None => arrive(),
            }
        });
        runner.task.set_value(Some(task));
    }

    /// Stops waiting for the statement in flight. The worker's answer is thrown away.
    pub fn cancel(self) {
        let Some(run) = self.runner.running.get_untracked() else {
            return;
        };
        let mut task = None;
        self.runner.task.update_value(|t| task = t.take());
        if let Some(task) = task {
            task.cancel();
        }
        self.runner.tickets.set_value(run.ticket + 1);
        self.settle();
        let sql = self
            .queries
            .tab(run.tab)
            .map(|t| t.document.text())
            .unwrap_or_default();
        let sql = sql.get(run.start..run.end).unwrap_or_default().to_owned();
        self.runner.say(
            Level::Error,
            "[57014] ERROR:  canceling statement due to user request".into(),
            None,
            None,
        );
        self.runner.remember(&sql, Outcome::Cancelled);
    }

    /// The statement in flight is over, one way or the other.
    pub(super) fn settle(self) {
        let runner = self.runner;
        runner.ticker.set_value(None);
        runner.arrival.set_value(None);
        runner.task.set_value(None);
        if let Some(run) = runner.running.get_untracked() {
            self.mark_running(run.tab, None);
        }
        runner.running.set(None);
    }

    /// Bands the statement being run, or clears the band.
    fn mark_running(self, tab: u32, span: Option<std::ops::Range<usize>>) {
        if let Some(editor) = self.queries.editor_untracked(tab) {
            match span {
                Some(span) => {
                    editor.clear_decorations("diagnostics");
                    editor.clear_gutter_marks("diagnostics");
                    editor.set_decorations(
                        "run",
                        vec![Decoration::line_background(span, "sqlw-running")],
                    );
                }
                None => editor.clear_decorations("run"),
            }
        }
    }
}
