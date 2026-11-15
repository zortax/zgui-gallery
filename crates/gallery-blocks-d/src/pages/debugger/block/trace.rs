use std::sync::Arc;

use super::sources::FileId;
use super::value::Typed;

/// One variable of a frame, and the line that declares it (for the inline value).
#[derive(Clone, PartialEq, Debug)]
pub struct Var {
    pub name: Arc<str>,
    pub value: Typed,
    pub line: Option<usize>,
}

/// The variables of a frame, or the statics: shared between every stop that has them.
pub type Vars = Arc<[Var]>;

/// One frame of a call stack.
#[derive(Clone, PartialEq, Debug)]
pub struct Frame {
    /// Which call this is, the same from the call to the return: what tells a frame that only
    /// moved on from a new call of the same function.
    pub call: u32,
    pub func: &'static str,
    pub module: &'static str,
    /// The file and the line (from zero), for a frame of the program's own code.
    pub at: Option<(FileId, usize)>,
    /// Where a library frame's code is, since the debugger has no source for it.
    pub lib: Option<&'static str>,
    pub locals: Vars,
}

impl Frame {
    /// `file.rs:12`, or the library location.
    pub fn place(&self) -> String {
        match (self.at, self.lib) {
            (Some((file, line)), _) => format!("{}:{}", file.name(), line + 1),
            (None, Some(lib)) => lib.to_owned(),
            (None, None) => "unknown source".to_owned(),
        }
    }
}

/// Where the program can stand still: before a line runs, or back in a caller after a return.
#[derive(Clone, PartialEq, Debug)]
pub struct Stop {
    /// The call stack, innermost first.
    pub frames: Arc<[Frame]>,
    pub statics: Vars,
    /// What the program printed since the stop before this one, and whether it went to stderr.
    pub out: Option<(Arc<str>, bool)>,
    /// Back in the caller on the line of the call, with the rest of the line still to run. A
    /// breakpoint is never hit here, and Step Over does not stop here.
    pub resumed: bool,
    /// The program panicked: the frames start in the standard library.
    pub panic: bool,
}

impl Stop {
    pub fn depth(&self) -> usize {
        self.frames.len()
    }

    /// The innermost frame with source.
    pub fn top_source(&self) -> usize {
        self.frames.iter().position(|f| f.at.is_some()).unwrap_or(0)
    }

    pub fn location(&self) -> Option<(FileId, usize)> {
        self.frames.first().and_then(|f| f.at)
    }
}

/// Every stop of one run of the program, in order.
pub struct Trace {
    pub stops: Vec<Stop>,
}
