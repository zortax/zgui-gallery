use std::rc::Rc;

use zgui::prelude::*;
use zgui_editor::{Decoration, GutterMark, UnderlineStyle};

use super::answer::Executed;
use super::execute::execute;
use super::lexer::statement_at;
use super::plan;
use super::runner::{Level, Outcome, Place};
use super::value::grouped;
use super::workbench::Workbench;

/// What comes back from the server, and where it goes.
impl Workbench {
    /// Shows what came back: rows in the grid, a plan, notices, or an error in the console.
    pub(super) fn apply(
        self,
        executed: Executed,
        sql: &str,
        tab: u32,
        start: usize,
        explain: bool,
    ) {
        let runner = self.runner;
        let (total, server) = (executed.latency_ms, executed.server_ms);
        match executed.answer {
            Ok(answer) => {
                if let Some(plan) = &answer.plan {
                    runner.plan.set(Some(Rc::new(plan::rows(plan))));
                }
                for notice in answer.notices {
                    runner.say(Level::Warning, notice, None, None);
                }
                if let Some(rows) = answer.rows {
                    let n = rows.rows.len();
                    self.grid.load(rows);
                    runner.summary.set(Some((n, total)));
                    let fetching = total.saturating_sub(server);
                    runner.say(
                        Level::Success,
                        format!(
                            "{} {} retrieved starting from 1 in {total} ms (execution: {server} ms, fetching: {fetching} ms)",
                            grouped(n),
                            if n == 1 { "row" } else { "rows" },
                        ),
                        None,
                        None,
                    );
                    runner.remember(sql, Outcome::Rows(n, total));
                    runner.show("results");
                } else {
                    runner.say(
                        Level::Success,
                        format!("{} completed in {total} ms", answer.tag),
                        None,
                        None,
                    );
                    runner.remember(sql, Outcome::Done(total));
                    if explain || answer.tag == "EXPLAIN" {
                        runner.show("plan");
                    }
                }
                if runner.manual.get_untracked() {
                    runner.pending.set(true);
                }
            }
            Err(error) => {
                let doc = self
                    .queries
                    .tab(tab)
                    .map(|t| t.document.text())
                    .unwrap_or_default();
                // An error at the end of the input underlines the last character written.
                let mut at = start + error.at.start..start + error.at.end;
                if at.is_empty() {
                    at = at.start.saturating_sub(1)..at.start;
                }
                let line = doc[..at.start.min(doc.len())].matches('\n').count();
                let line_start = doc[..at.start.min(doc.len())]
                    .rfind('\n')
                    .map_or(0, |n| n + 1);
                let col = doc[line_start..at.start.min(doc.len())].chars().count();
                if let Some(editor) = self.queries.editor_untracked(tab) {
                    editor.set_decorations(
                        "diagnostics",
                        vec![Decoration::underline(
                            at.clone(),
                            UnderlineStyle::Squiggly,
                            "sqlw-error",
                        )],
                    );
                    editor.set_gutter_marks(
                        "diagnostics",
                        vec![GutterMark::new(line, "●", "sqlw-error")],
                    );
                }
                let place = Place {
                    tab,
                    start: at.start,
                    end: at.end,
                    line,
                    col,
                };
                runner.say(
                    Level::Error,
                    format!("[{}] ERROR:  {}", sqlstate(&error.message), error.message),
                    error.hint.as_ref().map(|h| format!("HINT:  {h}")),
                    Some(place),
                );
                runner.remember(sql, Outcome::Failed);
                runner.show("messages");
            }
        }
    }

    /// The first statement of the first console has run before the window opened, so the
    /// workbench starts with a result, a plan and a line in the console.
    pub(super) fn run_at_start(self) {
        let Some(tab) = self.queries.tab(1) else {
            return;
        };
        let text = tab.document.text();
        let Some(range) = statement_at(&text, 0) else {
            return;
        };
        let mut executed = execute(&text[range.clone()], false);
        executed.latency_ms = 412;
        self.apply(executed, &text[range.clone()], 1, range.start, false);
    }
}

/// The SQLSTATE Postgres sends with an error.
fn sqlstate(message: &str) -> &'static str {
    match message {
        m if m.starts_with("syntax error") || m.starts_with("unterminated") => "42601",
        m if m.starts_with("relation") => "42P01",
        m if m.contains("GROUP BY") => "42803",
        m if m.starts_with("column") => "42703",
        m if m.starts_with("operator does not exist") => "42883",
        m if m.starts_with("invalid input syntax") => "22P02",
        m if m.starts_with("cannot execute") => "25006",
        m if m.starts_with("unrecognized configuration") => "42704",
        _ => "XX000",
    }
}
