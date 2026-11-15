use std::collections::BTreeSet;

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

const TASKS: [(&str, &str, &str); 5] = [
    ("TASK-8782", "Write the release notes", "In progress"),
    ("TASK-7878", "Fix the flaky login test", "Backlog"),
    ("TASK-7839", "Update the privacy policy", "Todo"),
    ("TASK-5562", "Migrate the billing service", "In progress"),
    ("TASK-8686", "Review the design tokens", "Done"),
];

type Selected = RwSignal<BTreeSet<&'static str>, LocalStorage>;

#[component]
pub fn TableSelection() -> impl IntoView {
    install_stylesheet("example-table-selection", include_str!("selection.css"));
    let selected: Selected = RwSignal::new_local(BTreeSet::from(["TASK-7839"]));
    // The header box is ticked, unticked or mixed, and writing it selects all or none.
    let all = Binding::controlled(
        Signal::derive_local(move || match selected.with(BTreeSet::len) {
            0 => Checked::No,
            n if n == TASKS.len() => Checked::Yes,
            _ => Checked::Mixed,
        }),
        move |next: Checked| {
            selected.set(if next == Checked::Yes {
                TASKS.iter().map(|task| task.0).collect()
            } else {
                BTreeSet::new()
            });
        },
    );

    view! {
        column(class = "table-selection") {
            Table(columns = "48px 110px 1fr 120px", label = "Tasks") {
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize) {
                            Checkbox(checked = all, a11y:label = "Select all")
                        }
                        TableHead(index = 1_usize) {"Task"}
                        TableHead(index = 2_usize) {"Title"}
                        TableHead(index = 3_usize) {"Status"}
                    }
                }
                TableBody {
                    {TASKS
                        .into_iter()
                        .enumerate()
                        .map(|(row, task)| {
                            view! { TaskRow(row = row, task = task, selected = selected) }
                                .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
            text(class = "table-selection__status") {{move || {
                format!("{} of {} row(s) selected.", selected.with(BTreeSet::len), TASKS.len())
            }}}
        }
    }
}

#[component]
fn TaskRow(
    row: usize,
    task: (&'static str, &'static str, &'static str),
    selected: Selected,
) -> impl IntoView {
    let (id, title, status) = task;
    let on = Signal::derive_local(move || selected.with(|set| set.contains(id)));
    let checked = Binding::controlled(
        Signal::derive_local(move || if on.get() { Checked::Yes } else { Checked::No }),
        move |next: Checked| {
            selected.update(|set| {
                if next == Checked::Yes {
                    set.insert(id);
                } else {
                    set.remove(id);
                }
            });
        },
    );

    view! {
        // `selected` highlights the row and tells a reader it is chosen.
        TableRow(index = row, selected = on) {
            TableCell(index = 0_usize) {
                Checkbox(checked = checked, a11y:label = format!("Select {id}"))
            }
            TableCell(index = 1_usize, header = true) {{id}}
            TableCell(index = 2_usize) {{title}}
            TableCell(index = 3_usize) { Badge(variant = BadgeVariant::Outline) {{status}} }
        }
    }
}
