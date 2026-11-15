use core::time::Duration;

use zgui::prelude::*;

use super::console::Kind;
use super::session::{Phase, Reason, Session};
use super::sources::FileId;
use super::trace::Stop;

/// How the stepping commands decide where to stop.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// The next line, inside a call if this line makes one.
    Into,
    /// The next line of this function, or the caller's when it returns.
    Over,
    /// Back in the caller.
    Out,
}

/// Where a walk through the recording ended.
enum Walk {
    /// Still going after the budget: a running program.
    Going(usize),
    Arrived(usize),
    Hit(usize, u32),
    Panicked(usize),
    Exited,
}

/// Stops a running program reads per tick of its timer.
const PER_TICK: usize = 6;

impl Session {
    /// F5: continue a paused program, or start one.
    pub fn resume(self) {
        match self.phase.get_untracked() {
            Phase::Paused(Reason::Exception) => self.exit(101),
            Phase::Paused(_) => self.go(None),
            Phase::Ended(_) => self.launch(false),
            Phase::Running => {}
        }
    }

    /// Runs until the program reaches `line` of `file`, or a breakpoint first.
    pub fn run_to(self, file: FileId, line: usize) {
        if matches!(self.phase.get_untracked(), Phase::Paused(r) if r != Reason::Exception) {
            self.go(Some((file, line)));
        }
    }

    /// F6: a running program stops wherever it has got to.
    pub fn pause(self) {
        if self.phase.get_untracked() == Phase::Running {
            self.ticker.set_value(None);
            self.arrive(self.cursor.get_value(), Reason::Pause);
        }
    }

    pub fn step(self, step: Step) {
        let Phase::Paused(reason) = self.phase.get_untracked() else {
            return;
        };
        if reason == Reason::Exception {
            self.exit(101);
            return;
        }
        let from = self.at.get_untracked();
        let depth = self.stop_at(from).depth();
        let accept = move |stop: &Stop| match step {
            Step::Into => true,
            Step::Over => stop.depth() < depth || (stop.depth() == depth && !stop.resumed),
            Step::Out => stop.depth() < depth,
        };
        self.finish(self.walk(from, usize::MAX, &accept));
    }

    /// Ctrl+Shift+F5: the program starts again from the top.
    pub fn restart(self) {
        self.launch(false);
    }

    /// Shift+F5: the program is ended where it stands.
    pub fn terminate(self) {
        if self.live_untracked() {
            self.ticker.set_value(None);
            self.phase.set(Phase::Ended(None));
            self.console.push(Kind::Info, "Debug session ended.");
        }
    }

    fn live_untracked(self) -> bool {
        !matches!(self.phase.get_untracked(), Phase::Ended(_))
    }

    /// Starts the program from its first line and runs it to the first breakpoint: at once while
    /// the block is built, and on a timer like any run after that.
    pub(super) fn launch(self, at_once: bool) {
        self.ticker.set_value(None);
        self.console.clear();
        self.console
            .push(Kind::Info, "Launching: /home/maya/calc/target/debug/calc");
        self.console.push(Kind::Info, "Launched process 48213");
        self.breakpoints.reset_hits();
        self.restore_sources();
        self.at.set(0);
        self.last.set(None);
        self.frame.set(0);
        self.cursor.set_value(0);
        if at_once {
            self.goal.set_value(None);
            let walk = self.walk(0, usize::MAX, &|_| false);
            self.finish(walk);
        } else {
            self.go(None);
        }
    }

    /// A program edited while no session ran is put back to the source that was built.
    fn restore_sources(self) {
        self.docs.with_value(|docs| {
            for (doc, file) in docs.iter().zip(FileId::ALL) {
                if doc.text() != file.source() {
                    doc.apply(vec![(0..doc.len_bytes(), file.source().to_owned())]);
                }
            }
        });
    }

    fn go(self, goal: Option<(FileId, usize)>) {
        self.goal.set_value(goal);
        self.cursor.set_value(self.at.get_untracked());
        self.phase.set(Phase::Running);
        // A running program is read a few stops at a time: periodic work, so a timer on the
        // window's clock, which dropping the handle (on pause, on stop, with the block) cancels.
        let ticker = self.clock.with_value(|clock| {
            clock
                .as_ref()
                .map(|clock| clock.set_interval(Duration::from_millis(30), move || self.tick()))
        });
        self.ticker.set_value(ticker);
    }

    fn tick(self) {
        let goal = self.goal.get_value();
        let accept =
            move |stop: &Stop| goal.is_some_and(|g| stop.location() == Some(g) && !stop.resumed);
        match self.walk(self.cursor.get_value(), PER_TICK, &accept) {
            Walk::Going(at) => self.cursor.set_value(at),
            done => self.finish(done),
        }
    }

    /// Moves forward from `from` until `accept` takes a stop, a breakpoint is hit or the program
    /// panics or ends, printing what the program prints on the way.
    fn walk(self, from: usize, budget: usize, accept: &dyn Fn(&Stop) -> bool) -> Walk {
        let len = self.trace.with_value(|t| t.stops.len());
        let mut at = from;
        for _ in 0..budget {
            at += 1;
            if at >= len {
                return Walk::Exited;
            }
            let stop = self.stop_at(at);
            if let Some((text, err)) = &stop.out {
                self.console
                    .push(if *err { Kind::Err } else { Kind::Out }, text);
            }
            if stop.panic {
                return Walk::Panicked(at);
            }
            if let Some((id, error)) = self.breakpoints.hit(&stop) {
                if let Some(error) = error {
                    self.console.push(
                        Kind::Error,
                        &format!("Breakpoint {id}: the condition could not be evaluated: {error}"),
                    );
                }
                return Walk::Hit(at, id);
            }
            if accept(&stop) {
                return Walk::Arrived(at);
            }
        }
        Walk::Going(at)
    }

    fn finish(self, walk: Walk) {
        self.ticker.set_value(None);
        match walk {
            Walk::Going(at) | Walk::Arrived(at) => self.arrive(at, Reason::Step),
            Walk::Hit(at, id) => self.arrive(at, Reason::Breakpoint(id)),
            Walk::Panicked(at) if self.breakpoints.panics.get_untracked() => {
                self.arrive(at, Reason::Exception);
            }
            Walk::Panicked(_) | Walk::Exited => self.exit(101),
        }
    }

    fn arrive(self, at: usize, reason: Reason) {
        let stop = self.stop_at(at);
        let frame = stop.top_source();
        // The stop paused at before; none after a launch, which starts from the entry stop.
        let before = self.at.get_untracked();
        self.last
            .set((before != 0 && before != at).then_some(before));
        self.at.set(at);
        self.frame.set(frame);
        if let Some((file, _)) = stop.frames.get(frame).and_then(|f| f.at) {
            self.shown.set(file);
        }
        self.phase.set(Phase::Paused(reason));
        self.moves.update(|n| *n += 1);
    }

    fn exit(self, code: i32) {
        self.ticker.set_value(None);
        self.phase.set(Phase::Ended(Some(code)));
        self.console
            .push(Kind::Info, &format!("Process exited with code {code}."));
    }
}
