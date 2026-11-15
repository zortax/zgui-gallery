use zgui::prelude::*;

use super::data::{Priority, Stage, Task};

/// A card being dragged: which one, where the pointer is relative to the board, and which
/// column it is over.
#[derive(Clone, PartialEq, Debug)]
pub struct Drag {
    pub id: u32,
    pub title: String,
    pub x: f32,
    pub y: f32,
    pub over: Option<Stage>,
}

/// The board's state, shared by every column and card. Every field is a signal handle, so
/// the struct is `Copy` and moves freely into listeners and menu callbacks.
#[derive(Copy, Clone)]
pub struct Board {
    pub tasks: RwSignal<Vec<Task>, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// The column whose add-card form is open.
    pub adding: RwSignal<Option<Stage>, LocalStorage>,
    /// The card to focus once it has been rebuilt in its new column.
    pub focus: RwSignal<Option<u32>, LocalStorage>,
    pub drag: RwSignal<Option<Drag>, LocalStorage>,
    /// The board element and each column's element, for hit-testing a drag.
    pub root: NodeRef,
    columns: StoredValue<Vec<(Stage, NodeRef)>, LocalStorage>,
}

impl Board {
    pub fn new(tasks: Vec<Task>) -> Self {
        Self {
            tasks: RwSignal::new_local(tasks),
            query: RwSignal::new_local(String::new()),
            adding: RwSignal::new_local(None),
            focus: RwSignal::new_local(None),
            drag: RwSignal::new_local(None),
            root: NodeRef::new(),
            columns: StoredValue::new_local(Vec::new()),
        }
    }

    /// The cards of one column that match the search, in board order.
    pub fn cards(self, stage: Stage) -> Vec<Task> {
        let query = self.query.get().trim().to_lowercase();
        self.tasks.with(|tasks| {
            tasks
                .iter()
                .filter(|t| t.stage == stage)
                .filter(|t| query.is_empty() || t.title.to_lowercase().contains(&query))
                .cloned()
                .collect()
        })
    }

    /// Moves a card to the bottom of another column.
    pub fn move_to(self, id: u32, stage: Stage) {
        self.tasks.update(|tasks| {
            if let Some(index) = tasks.iter().position(|t| t.id == id && t.stage != stage) {
                let mut task = tasks.remove(index);
                task.stage = stage;
                tasks.push(task);
            }
        });
    }

    /// Moves a card one column left or right and keeps the keyboard focus on it.
    pub fn shift(self, id: u32, by: isize) {
        let stage = self.tasks.with_untracked(|tasks| {
            tasks
                .iter()
                .find(|t| t.id == id)
                .and_then(|t| t.stage.step(by))
        });
        if let Some(stage) = stage {
            self.focus.set(Some(id));
            self.move_to(id, stage);
        }
    }

    pub fn add(self, stage: Stage, title: String) {
        self.tasks.update(|tasks| {
            let id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            tasks.push(Task {
                id,
                code: format!("WEB-{}", 100 + id),
                title,
                stage,
                priority: Priority::Medium,
                labels: Vec::new(),
                assignee: None,
                due: None,
                overdue: false,
                comments: 0,
            });
        });
    }

    pub fn remove(self, id: u32) {
        self.tasks.update(|tasks| tasks.retain(|t| t.id != id));
    }

    pub fn register_column(self, stage: Stage, node: NodeRef) {
        self.columns
            .update_value(|columns| columns.push((stage, node)));
    }

    /// Where a window position falls relative to the board, in CSS pixels.
    pub fn local(self, x: f32, y: f32) -> (f32, f32) {
        let scale = self.root.scale();
        self.root.window_bounds().map_or((x, y), |b| {
            (x - b.origin.x.0 / scale, y - b.origin.y.0 / scale)
        })
    }

    /// The column under a window position.
    pub fn column_at(self, x: f32, y: f32) -> Option<Stage> {
        self.columns.with_value(|columns| {
            columns.iter().find_map(|(stage, node)| {
                let scale = node.scale();
                let b = node.window_bounds()?;
                let (left, top) = (b.origin.x.0 / scale, b.origin.y.0 / scale);
                let (right, bottom) =
                    (left + b.size.width.0 / scale, top + b.size.height.0 / scale);
                (x >= left && x <= right && y >= top && y <= bottom).then_some(*stage)
            })
        })
    }
}
