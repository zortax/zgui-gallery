use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use zgui::prelude::*;

use super::session::Session;
use super::trace::{Frame, Var};
use super::value::{Tone, Typed};

/// The height of one row of the variables tree, in CSS pixels. Rows are placed at `index × ROW`.
pub const VAR_ROW: f32 = 22.0;

/// One shown row of the variables tree.
#[derive(Clone, PartialEq, Debug)]
pub struct VarRow {
    /// `locals`, `locals/env`, `locals/env/vars/["qty"]`: what keys the row and keeps it open.
    pub path: Arc<str>,
    pub depth: usize,
    pub name: Arc<str>,
    pub value: Arc<str>,
    pub ty: Arc<str>,
    pub tone: Tone,
    pub parent: bool,
    pub open: bool,
    /// A scope heading, Locals or Statics.
    pub scope: bool,
}

/// What the variables tree keeps of its own: which nodes are open and which row is selected.
#[derive(Copy, Clone)]
pub struct VarTree {
    pub open: RwSignal<HashSet<Arc<str>>, LocalStorage>,
    pub selected: RwSignal<Option<Arc<str>>, LocalStorage>,
    /// The mounted row of the selected path, named as the list's active descendant.
    pub current: RwSignal<Option<NodeRef>, LocalStorage>,
    /// The tree's scroll region, which keeps the selected row in view.
    pub port: NodeRef,
}

impl VarTree {
    pub fn new() -> Self {
        let open = ["locals", "statics", "locals/env", "locals/expr"]
            .into_iter()
            .map(Arc::from)
            .collect();
        Self {
            open: RwSignal::new_local(open),
            selected: RwSignal::new_local(None),
            current: RwSignal::new_local(None),
            port: NodeRef::new(),
        }
    }

    pub fn toggle(self, path: &Arc<str>) {
        self.open.update(|open| {
            if !open.remove(path) {
                open.insert(path.clone());
            }
        });
    }

    /// Closes everything but the two scopes.
    pub fn collapse_all(self) {
        self.open
            .set(["locals", "statics"].into_iter().map(Arc::from).collect());
    }

    pub fn set_open(self, path: &Arc<str>, yes: bool) {
        if self.open.with_untracked(|o| o.contains(path)) != yes {
            self.toggle(path);
        }
    }

    pub fn mark_row(self, node: NodeRef, selected: bool) {
        let named = self.current.get_untracked() == Some(node);
        if selected && !named {
            self.current.set(Some(node));
        } else if !selected && named {
            self.current.set(None);
        }
    }
}

fn push_var(
    rows: &mut Vec<VarRow>,
    open: &HashSet<Arc<str>>,
    path: Arc<str>,
    name: Arc<str>,
    value: &Typed,
    depth: usize,
) {
    let is_open = value.has_children() && open.contains(&path);
    rows.push(VarRow {
        path: path.clone(),
        depth,
        name,
        value: value.summary().into(),
        ty: value.ty.clone(),
        tone: value.tone(),
        parent: value.has_children(),
        open: is_open,
        scope: false,
    });
    if is_open {
        for (label, child) in value.children() {
            let child_path: Arc<str> = format!("{path}/{label}").into();
            push_var(rows, open, child_path, label, &child, depth + 1);
        }
    }
}

fn push_scope(
    rows: &mut Vec<VarRow>,
    open: &HashSet<Arc<str>>,
    key: &str,
    title: &str,
    vars: &[Var],
) {
    let path: Arc<str> = key.into();
    let is_open = open.contains(&path);
    rows.push(VarRow {
        path: path.clone(),
        depth: 0,
        name: title.into(),
        value: if vars.is_empty() { "no variables" } else { "" }.into(),
        ty: "".into(),
        tone: Tone::Plain,
        parent: !vars.is_empty(),
        open: is_open && !vars.is_empty(),
        scope: true,
    });
    if is_open {
        for var in vars {
            let child: Arc<str> = format!("{key}/{}", var.name).into();
            push_var(rows, open, child, var.name.clone(), &var.value, 1);
        }
    }
}

/// Every path of a frame's values and its text, open or not, for telling what changed.
fn flatten(prefix: &str, value: &Typed, out: &mut HashMap<String, String>) {
    out.insert(prefix.to_owned(), value.summary());
    for (label, child) in value.children() {
        flatten(&format!("{prefix}/{label}"), &child, out);
    }
}

fn values(frame: &Frame, statics: &[Var]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for var in frame.locals.iter() {
        flatten(&format!("locals/{}", var.name), &var.value, &mut out);
    }
    for var in statics {
        flatten(&format!("statics/{}", var.name), &var.value, &mut out);
    }
    out
}

impl Session {
    /// The rows of the variables tree: the selected frame's locals and the statics, with the
    /// open nodes' children under them. Tracked.
    pub fn var_rows(self) -> Vec<VarRow> {
        let Some(frame) = self.selected_frame() else {
            return Vec::new();
        };
        let stop = self.stop();
        self.vars.open.with(|open| {
            let mut rows = Vec::new();
            push_scope(&mut rows, open, "locals", "Locals", &frame.locals);
            push_scope(&mut rows, open, "statics", "Statics", &stop.statics);
            rows
        })
    }

    /// The paths whose value changed since the program last paused, in the selected frame, and
    /// the locals that came into scope: compared with the same call's frame then, so a new call
    /// flashes nothing. Tracked.
    pub fn changed(self) -> HashSet<String> {
        let (Some(frame), Some(last)) = (self.selected_frame(), self.last.get()) else {
            return HashSet::new();
        };
        if !self.paused() {
            return HashSet::new();
        }
        let before = self.stop_at(last);
        let Some(then) = before.frames.iter().find(|f| f.call == frame.call) else {
            return HashSet::new();
        };
        let now = values(&frame, &self.stop().statics);
        let was = values(then, &before.statics);
        now.into_iter()
            .filter(|(path, text)| match was.get(path) {
                Some(old) => old != text,
                // A local that has just come into scope, such as the result of a call.
                None => path.matches('/').count() == 1,
            })
            .map(|(path, _)| path)
            .collect()
    }
}
