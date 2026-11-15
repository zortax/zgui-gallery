//! Apply: the queued operations are carried out one after another, step by step, while the
//! progress dialog follows along. A timer started through the window's clock (kept in the
//! block's state) ticks the simulation, so it runs on after the confirmation closes.

use std::time::Duration;

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::format;
use super::partitioner::Partitioner;
use super::plan::preview;
use super::run::{LineKind, LogLine};
use super::steps::plan;

/// How often the simulation advances, in milliseconds.
const TICK: u64 = 80;

impl Partitioner {
    /// The confirmation was accepted.
    pub fn start_apply(self) {
        let ops = self.ops.get_untracked();
        if ops.is_empty() {
            return;
        }
        self.drag.set(None);
        let base = self.base.get_untracked();
        let planned = ops
            .iter()
            .enumerate()
            .map(|(i, op)| {
                let before = preview(&base, &ops[..i]);
                plan(op, before.iter().find(|p| p.id == op.part))
            })
            .collect::<Vec<_>>();
        let run = self.run;
        run.total.set(planned.len());
        run.index.set(0);
        run.current.set(planned[0].title.clone());
        run.step.set(String::new());
        run.op_progress.set(0.0);
        run.overall.set(0.0);
        run.elapsed.set(0);
        run.done.set(false);
        run.log.set(Vec::new());
        run.plan.set_value(planned);
        run.written.set_value(0);
        run.clock.set_value(0);
        run.open.set(true);
        let Some(timers) = self.timers.get_value() else {
            return;
        };
        let ticker = timers.set_interval(Duration::from_millis(TICK), move || self.tick());
        run.ticker.set_value(Some(ticker));
    }

    /// Where the run is now: the bars, the clock, the labels, and any log lines due.
    fn tick(self) {
        let run = self.run;
        // The run's own clock advances by one interval per tick, so it keeps the window's time.
        let now = run.clock.get_value() + TICK;
        run.clock.set_value(now);
        let planned = run.plan.get_value();
        let total: u64 = planned.iter().map(|p| p.ms()).sum();
        let mut lines = Vec::new();
        let mut written = run.written.get_value();
        let mut at = 0;
        let mut seen = 0;
        let mut current = None;
        for (i, op) in planned.iter().enumerate() {
            let op_start = at;
            for (j, step) in op.steps.iter().enumerate() {
                if at <= now && seen >= written {
                    if j == 0 {
                        lines.push((LineKind::Op, op.title.clone()));
                    }
                    lines.push((LineKind::Step, step.text.clone()));
                    if let Some(command) = &step.command {
                        lines.push((LineKind::Command, command.clone()));
                    }
                    written += 1;
                }
                if at <= now && now < at + step.ms {
                    current = Some((
                        i,
                        step.text.clone(),
                        (now - op_start) as f64 / op.ms() as f64,
                    ));
                }
                at += step.ms;
                seen += 1;
            }
        }
        run.written.set_value(written);
        if !lines.is_empty() {
            run.log.update(|log| {
                for (kind, text) in lines {
                    let id = log.len() as u32;
                    log.push(LogLine { id, kind, text });
                }
            });
            let end = Point::new(DevicePx(0.0), DevicePx(1.0e9));
            run.log_port
                .scroll_to(ScrollTarget::Offset(end), ScrollBehavior::Instant);
        }
        run.elapsed.set(now / 1000);
        run.overall
            .set((now as f64 / total.max(1) as f64 * 100.0).min(100.0));
        match current {
            Some((i, step, fraction)) => {
                if run.index.get_untracked() != i {
                    run.index.set(i);
                    run.current.set(planned[i].title.clone());
                }
                run.step.set(step);
                run.op_progress.set(fraction * 100.0);
            }
            None if now >= total => self.finish(),
            None => {}
        }
    }

    /// Every operation is done: the disks are what the preview showed.
    fn finish(self) {
        let run = self.run;
        run.ticker.set_value(None);
        let applied = self.preview.get_untracked().into_iter().map(|mut p| {
            if p.fresh && p.fs.holds_files() {
                p.mount_point = match p.label.is_empty() {
                    true => format!("/mnt/{}", Self::name_of(&p)),
                    false => format!("/mnt/{}", p.label.to_lowercase()),
                };
            }
            p.pending = false;
            p.fresh = false;
            p
        });
        self.base.set(applied.collect());
        self.ops.set(Vec::new());
        let count = run.total.get_untracked();
        run.index.set(count.saturating_sub(1));
        run.op_progress.set(100.0);
        run.overall.set(100.0);
        run.step.set(String::new());
        run.done.set(true);
        let summary = match count {
            1 => "1 operation applied successfully".to_owned(),
            n => format!("All {n} operations applied successfully"),
        };
        run.current.set(summary.clone());
        run.log.update(|log| {
            let id = log.len() as u32;
            log.push(LogLine {
                id,
                kind: LineKind::Done,
                text: format!(
                    "{summary} in {}",
                    format::clock(run.elapsed.get_untracked())
                ),
            });
        });
        let end = Point::new(DevicePx(0.0), DevicePx(1.0e9));
        run.log_port
            .scroll_to(ScrollTarget::Offset(end), ScrollBehavior::Instant);
    }

    pub fn close_progress(self) {
        let run = self.run;
        if !run.done.get_untracked() {
            return;
        }
        run.open.set(false);
        if let Some(toasts) = self.toasts.get_value() {
            toasts.push(
                Toast::new("Changes applied")
                    .description(run.current.get_untracked())
                    .kind(ToastKind::Success),
            );
        }
    }
}
