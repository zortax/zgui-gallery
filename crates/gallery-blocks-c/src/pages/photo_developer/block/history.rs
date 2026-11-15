use zgui::prelude::*;

use super::darkroom::Darkroom;
use super::data::Photo;
use super::edit::Edit;
use super::param::Param;

/// How many steps a photo keeps, so the panel's two-digit count always fits.
const DEPTH: usize = 99;

/// One recorded state of a photo's settings, named after what changed.
#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    pub id: u32,
    pub label: String,
    pub value: String,
    pub edit: Edit,
}

/// A photo's steps, oldest first, and which one the photo is at.
#[derive(Clone, PartialEq, Debug)]
pub struct History {
    pub steps: Vec<Step>,
    pub at: usize,
}

impl History {
    /// A history that starts at import and applies `changes` one at a time.
    pub fn replay(photo: &Photo, changes: &[(Param, f64)], next_id: &mut u32) -> Self {
        let mut edit = Edit::as_shot(photo);
        let mut steps = vec![Step {
            id: take(next_id),
            label: "Import".to_owned(),
            value: String::new(),
            edit,
        }];
        for &(param, value) in changes {
            let before = edit;
            edit.set(param, value);
            let (label, value) = describe(&before, &edit);
            steps.push(Step {
                id: take(next_id),
                label,
                value,
                edit,
            });
        }
        let at = steps.len() - 1;
        Self { steps, at }
    }

    pub fn edit(&self) -> Edit {
        self.steps[self.at].edit
    }
}

fn take(next_id: &mut u32) -> u32 {
    *next_id += 1;
    *next_id
}

/// What a step is called: the one setting that changed and its new value, or a summary.
fn describe(before: &Edit, after: &Edit) -> (String, String) {
    let changed: Vec<Param> = before.changed(after).collect();
    match changed.as_slice() {
        [param] => {
            let value = after.get(*param);
            (
                param.name().to_owned(),
                format!("{} {}", param.format(value), param.unit())
                    .trim_end()
                    .to_owned(),
            )
        }
        [] if before.crop != after.crop => {
            let c = after.crop;
            (
                "Crop".to_owned(),
                format!("{:.0} × {:.0}%", c.w * 100.0, c.h * 100.0),
            )
        }
        [] => (
            "Tone curve".to_owned(),
            match after.curve.preset() {
                Some("medium") => "Medium".to_owned(),
                Some("strong") => "Strong".to_owned(),
                Some(_) => "Linear".to_owned(),
                None => "Custom".to_owned(),
            },
        ),
        many => (
            "Several settings".to_owned(),
            format!("{} changed", many.len()),
        ),
    }
}

/// Undo, redo and jumping to a step. A drag changes the settings on every move but is
/// recorded once, when it ends: that is what `commit` is for.
impl Darkroom {
    /// Records the current settings as a step, named after what changed, if anything did.
    pub fn commit(self) {
        let edit = self.edit_untracked();
        let before = self.recorded();
        if before == edit {
            return;
        }
        let (label, value) = describe(&before, &edit);
        self.push(label, value, edit);
    }

    /// Records the current settings as a step with a name of the caller's choosing.
    pub fn commit_as(self, label: &str, value: &str) {
        let edit = self.edit_untracked();
        if self.recorded() == edit {
            return;
        }
        self.push(label.to_owned(), value.to_owned(), edit);
    }

    fn recorded(self) -> Edit {
        let photo = self.current.get_untracked();
        self.histories.with_untracked(|h| h[photo].edit())
    }

    fn push(self, label: String, value: String, edit: Edit) {
        let photo = self.current.get_untracked();
        let id = self.next_id.get_value() + 1;
        self.next_id.set_value(id);
        self.histories.update(|histories| {
            let history = &mut histories[photo];
            history.steps.truncate(history.at + 1);
            history.steps.push(Step {
                id,
                label,
                value,
                edit,
            });
            if history.steps.len() > DEPTH {
                history.steps.remove(1);
            }
            history.at = history.steps.len() - 1;
        });
    }

    /// The current photo's steps and the one it is at.
    pub fn history(self) -> History {
        let photo = self.current.get();
        self.histories.with(|h| h[photo].clone())
    }

    pub fn can_undo(self) -> bool {
        let photo = self.current.get();
        self.histories.with(|h| h[photo].at > 0)
    }

    pub fn can_redo(self) -> bool {
        let photo = self.current.get();
        self.histories
            .with(|h| h[photo].at + 1 < h[photo].steps.len())
    }

    pub fn undo(self) {
        self.commit();
        let photo = self.current.get_untracked();
        let at = self.histories.with_untracked(|h| h[photo].at);
        if at > 0 {
            self.jump(at - 1);
        }
    }

    pub fn redo(self) {
        let photo = self.current.get_untracked();
        let (at, len) = self
            .histories
            .with_untracked(|h| (h[photo].at, h[photo].steps.len()));
        if at + 1 < len {
            self.jump(at + 1);
        }
    }

    /// Goes back or forward to a step. The later steps stay until a new change replaces them.
    pub fn jump(self, step: usize) {
        let photo = self.current.get_untracked();
        let mut edit = None;
        self.histories.update(|histories| {
            let history = &mut histories[photo];
            if step < history.steps.len() {
                history.at = step;
                edit = Some(history.steps[step].edit);
            }
        });
        if let Some(edit) = edit {
            self.edits.update(|edits| edits[photo] = edit);
        }
    }

    /// Whether a photo's settings differ from how it was shot.
    pub fn is_edited(self, photo: usize) -> bool {
        self.histories
            .with(|h| h[photo].edit() != h[photo].steps[0].edit)
    }
}
