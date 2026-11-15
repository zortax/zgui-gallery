use std::collections::BTreeSet;
use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Priority, Status, Task, tasks};
use super::pagination::TablePaginationProps;
use super::task_table::TaskTableProps;
use super::toolbar::TaskToolbarProps;

const CSS: &str = include_str!("block.css");

/// Everything the toolbar, the table and the pager share.
///
/// The tasks are the stored truth. The faceted filters narrow them before they reach the
/// `DataModel`, which owns the search text, the sort, the selection and the page.
#[derive(Copy, Clone)]
pub struct Board {
    pub tasks: RwSignal<Vec<Task>, LocalStorage>,
    pub statuses: RwSignal<BTreeSet<Status>, LocalStorage>,
    pub priorities: RwSignal<BTreeSet<Priority>, LocalStorage>,
    pub show_status: RwSignal<bool, LocalStorage>,
    pub show_priority: RwSignal<bool, LocalStorage>,
    pub model: DataModel<Task>,
}

impl Board {
    pub fn current() -> Self {
        use_local_context::<Self>().expect("the tasks block provides a Board")
    }

    /// The task with `id`, read reactively, so a row follows edits to its own task.
    pub fn task(self, id: u32) -> Option<Task> {
        self.tasks
            .with(|tasks| tasks.iter().find(|task| task.id == id).cloned())
    }

    pub fn update(self, id: u32, change: impl FnOnce(&mut Task)) {
        self.tasks.update(|tasks| {
            if let Some(task) = tasks.iter_mut().find(|task| task.id == id) {
                change(task);
            }
        });
    }

    pub fn filtered(self) -> bool {
        !self.model.filter().is_empty()
            || !self.statuses.with(BTreeSet::is_empty)
            || !self.priorities.with(BTreeSet::is_empty)
    }

    pub fn reset(self) {
        self.model.set_filter("");
        self.statuses.set(BTreeSet::new());
        self.priorities.set(BTreeSet::new());
    }
}

/// An issue tracker: search and faceted filters, a sortable, selectable table with row
/// actions, and pagination.
#[component]
pub fn TasksBlock() -> impl IntoView {
    install_stylesheet("block-tasks", CSS);
    let tasks = RwSignal::new_local(tasks());
    let statuses = RwSignal::new_local(BTreeSet::new());
    let priorities = RwSignal::new_local(BTreeSet::new());
    let rows = Signal::derive_local(move || {
        let statuses = statuses.get();
        let priorities = priorities.get();
        tasks
            .get()
            .into_iter()
            .filter(|task| statuses.is_empty() || statuses.contains(&task.status))
            .filter(|task| priorities.is_empty() || priorities.contains(&task.priority))
            .collect::<Vec<_>>()
    });
    // The columns the model sorts by. Each compares the rows themselves, so priorities sort
    // from low to high rather than alphabetically.
    let columns = Rc::new(vec![
        Column::new("task", "Task", Task::code).sortable_by(|a: &Task, b: &Task| a.id.cmp(&b.id)),
        Column::new("title", "Title", |task: &Task| task.title.clone())
            .sortable_by(|a: &Task, b: &Task| a.title.cmp(&b.title)),
        Column::new("status", "Status", |task: &Task| {
            task.status.facet().label.to_owned()
        })
        .sortable_by(|a: &Task, b: &Task| a.status.cmp(&b.status)),
        Column::new("priority", "Priority", |task: &Task| {
            task.priority.facet().label.to_owned()
        })
        .sortable_by(|a: &Task, b: &Task| a.priority.cmp(&b.priority)),
    ]);
    let search: RowMatch<Task> = Rc::new(|task: &Task, needle: &str| {
        let needle = needle.to_lowercase();
        task.title.to_lowercase().contains(&needle) || task.code().to_lowercase().contains(&needle)
    });
    let model = DataModel::new(
        rows,
        |task: &Task| task.id.to_string(),
        columns,
        Some(search),
        Page::of(10),
    );
    provide_local_context(Board {
        tasks,
        statuses,
        priorities,
        show_status: RwSignal::new_local(true),
        show_priority: RwSignal::new_local(true),
        model,
    });

    view! {
        column(class = "tasks") {
            row(class = "tasks__header") {
                column(class = "tasks__titles") {
                    text(class = "tasks__title") {"Welcome back!"}
                    text(class = "tasks__lead") {"Here’s a list of your tasks for this month."}
                }
                Avatar(label = "Sofia Davis") {
                    AvatarFallback {"SD"}
                    AvatarBadge(label = "Online")
                }
            }
            TaskToolbar()
            // Only the table scrolls, between the toolbar and the pager.
            scroll(class = "tasks__scroll") {
                TaskTable()
            }
            TablePagination()
        }
    }
}
