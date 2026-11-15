//! The recorder the `play_*` files drive. Each of them mirrors one function of `calc` statement
//! by statement: `call` and `ret` open and close its frame, `line("…")` records a stop before
//! the line holding that text, and `own`/`set`/`unset` keep the frame's locals as the code
//! changes them. What the program prints rides on the next stop.

use std::sync::Arc;

use super::sources::FileId;
use super::trace::{Frame, Stop, Trace, Var};
use super::value::Typed;
use super::world::World;

/// Where a local's value comes from when a stop is recorded.
#[derive(Clone)]
pub enum Slot {
    /// A value the frame owns, as it was last set.
    Own(Typed),
    /// The `Env` that `main` owns, seen through a reference with this type: read from the world
    /// at each stop, so every frame that borrows it shows the current value.
    Env(&'static str),
    /// The `Parser` that `parse` owns, the same way.
    Parser(&'static str),
}

/// A local of a frame being recorded, and the line that declares it (for the inline value).
struct Local {
    name: Arc<str>,
    slot: Slot,
    line: usize,
}

/// A frame on the recorder's stack: a call that has not returned yet.
struct Open {
    call: u32,
    func: &'static str,
    module: &'static str,
    file: FileId,
    /// The line of the `fn`, where line markers are looked for from.
    head: usize,
    /// The line the frame stands on.
    line: usize,
    locals: Vec<Local>,
}

/// Records one run of `calc`: the call stack and every local at each stop.
pub struct Machine {
    /// The state that outlives a frame: the environment, the parser and the statics.
    pub world: World,
    stack: Vec<Open>,
    stops: Vec<Stop>,
    /// Printed since the last stop, and whether it went to stderr.
    out: Option<(String, bool)>,
    calls: u32,
}

impl Machine {
    pub fn new() -> Self {
        Self {
            world: World::default(),
            stack: Vec::new(),
            stops: Vec::new(),
            out: None,
            calls: 0,
        }
    }

    pub fn finish(self) -> Trace {
        Trace { stops: self.stops }
    }

    /// Enters a function whose header line contains `head`, with its parameters.
    pub fn call(
        &mut self,
        func: &'static str,
        module: &'static str,
        file: FileId,
        head: &str,
        params: Vec<(&str, Slot)>,
    ) {
        let line = find(file, 0, head);
        self.calls += 1;
        let locals = params
            .into_iter()
            .map(|(name, slot)| Local {
                name: name.into(),
                slot,
                line,
            })
            .collect();
        self.stack.push(Open {
            call: self.calls,
            func,
            module,
            file,
            head: line,
            line,
            locals,
        });
    }

    /// A stop where the function was entered, before its first line: the program's start.
    pub fn entry(&mut self) {
        self.record(Kind::Resumed);
    }

    /// Leaves the current function, and stops in the caller on the line of the call, with the
    /// rest of that line still to run.
    pub fn ret(&mut self) {
        self.stack.pop();
        if !self.stack.is_empty() {
            self.record(Kind::Resumed);
        }
    }

    /// Stops before the line containing `marker`, looked for from the function's header.
    pub fn line(&mut self, marker: &str) {
        let top = self.top();
        let line = find(top.file, top.head, marker);
        self.goto(line);
    }

    /// Stops before the first line containing `marker` after the one containing `after`: for a
    /// marker such as `i += 1;` that the function has more than once.
    pub fn line_in(&mut self, after: &str, marker: &str) {
        let top = self.top();
        let from = find(top.file, top.head, after);
        let line = find(top.file, from + 1, marker);
        self.goto(line);
    }

    fn goto(&mut self, line: usize) {
        self.top_mut().line = line;
        self.record(Kind::Line);
    }

    /// Sets a local of the current frame, declared on the current line if it is new.
    pub fn set(&mut self, name: &str, slot: Slot) {
        let top = self.top_mut();
        let line = top.line;
        match top.locals.iter_mut().find(|l| l.name.as_ref() == name) {
            Some(local) => local.slot = slot,
            None => top.locals.push(Local {
                name: name.into(),
                slot,
                line,
            }),
        }
    }

    pub fn own(&mut self, name: &str, value: Typed) {
        self.set(name, Slot::Own(value));
    }

    /// A local bound on the line containing `marker` without the program stopping there, such
    /// as a match arm's bindings.
    pub fn own_on(&mut self, marker: &str, name: &str, value: Typed) {
        let top = self.top_mut();
        let line = find(top.file, top.head, marker);
        top.locals.retain(|l| l.name.as_ref() != name);
        top.locals.push(Local {
            name: name.into(),
            slot: Slot::Own(value),
            line,
        });
    }

    /// Locals going out of scope at the end of a block.
    pub fn unset(&mut self, names: &[&str]) {
        self.top_mut()
            .locals
            .retain(|l| !names.contains(&l.name.as_ref()));
    }

    /// Output for the next stop to carry.
    pub fn print(&mut self, text: &str, stderr: bool) {
        match &mut self.out {
            Some((buffer, _)) => buffer.push_str(text),
            None => self.out = Some((text.to_owned(), stderr)),
        }
    }

    /// The program panics in the current frame: one last stop, whose stack starts in the
    /// standard library's frames `library` (function, module, location), innermost first.
    pub fn panic(&mut self, library: &[(&'static str, &'static str, &'static str)]) {
        self.record(Kind::Panic);
        let stop = self.stops.last_mut().expect("the panic's stop");
        let library = library
            .iter()
            .enumerate()
            .map(|(n, (func, module, lib))| Frame {
                call: 10_000 + n as u32,
                func,
                module,
                at: None,
                lib: Some(lib),
                locals: Arc::from(Vec::new()),
            });
        stop.frames = library.chain(stop.frames.iter().cloned()).collect();
    }

    fn top(&self) -> &Open {
        self.stack.last().expect("a function is running")
    }

    fn top_mut(&mut self) -> &mut Open {
        self.stack.last_mut().expect("a function is running")
    }

    /// Records a stop: every open frame, innermost first, with its locals read now.
    fn record(&mut self, kind: Kind) {
        let frames = self
            .stack
            .iter()
            .rev()
            .map(|open| Frame {
                call: open.call,
                func: open.func,
                module: open.module,
                at: Some((open.file, open.line)),
                lib: None,
                locals: open
                    .locals
                    .iter()
                    .map(|local| Var {
                        name: local.name.clone(),
                        value: self.world.resolve(&local.slot),
                        line: Some(local.line),
                    })
                    .collect(),
            })
            .collect();
        self.stops.push(Stop {
            frames,
            statics: self.world.statics().into(),
            out: self.out.take().map(|(text, err)| (text.into(), err)),
            resumed: kind == Kind::Resumed,
            panic: kind == Kind::Panic,
        });
    }
}

/// What kind of stop is recorded.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Before a line runs.
    Line,
    /// Back in a caller with the rest of the line to run, or at the program's entry.
    Resumed,
    /// Where the program panicked.
    Panic,
}

/// The first line at or after `from` that is exactly `marker` once trimmed, or else that
/// contains it.
fn find(file: FileId, from: usize, marker: &str) -> usize {
    let lines: Vec<&str> = file.source().lines().collect();
    let exact = (from..lines.len()).find(|&n| lines[n].trim() == marker);
    exact
        .or_else(|| (from..lines.len()).find(|&n| lines[n].contains(marker)))
        .unwrap_or_else(|| panic!("no line `{marker}` in {}", file.name()))
}
