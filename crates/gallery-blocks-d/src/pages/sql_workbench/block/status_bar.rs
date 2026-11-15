use zgui::prelude::*;
use zgui::{component, view};

use super::catalog::{DATABASE, HOST, SEARCH_PATH, SERVER};
use super::workbench::Workbench;

/// The connection, the transaction mode and the caret.
///
/// The items on the left share one wrapping line of fixed height that clips, so where the
/// pane is narrow the last ones wrap onto a line nobody sees and go whole, never cut. The
/// caret sits apart on the right in a slot sized for "Ln 999, Col 999", and the two
/// transaction modes share one stacked cell.
#[component]
pub fn StatusBar(bench: Workbench) -> impl IntoView {
    let (queries, runner) = (bench.queries, bench.runner);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let caret = move || {
        let editor = queries.editor(queries.active.get());
        let at = editor
            .map(|e| e.cursor_position().get())
            .unwrap_or_default();
        format!("Ln {}, Col {}", at.line + 1, at.col + 1)
    };
    let auto = move || on(!runner.manual.get());
    let manual = move || on(runner.manual.get());

    view! {
        row(class = "sqlw-status", a11y:role = {Role::Status}) {
            row(class = "sqlw-status__items") {
                row(class = "sqlw-status__item sqlw-status__conn") {
                    box(class = "sqlw-status__dot")
                    text {{format!("{DATABASE} · {HOST}:5432")}}
                }
                control(
                    class = "sqlw-status__item sqlw-status__tx",
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::Switch},
                    a11y:label = "Manual commit",
                    a11y:toggled_on = move || runner.manual.get(),
                    on:click = move |_| {
                        runner.manual.update(|m| *m = !*m);
                        runner.pending.set(false);
                    }
                ) {
                    box(class = "sqlw-swap") {
                        text(class = "sqlw-swap__face", attr:data-on = auto) {"Auto-commit"}
                        text(class = "sqlw-swap__face", attr:data-on = manual) {"Manual commit"}
                    }
                }
                text(class = "sqlw-status__item sqlw-status__ro") {"Read-only"}
                text(class = "sqlw-status__item") {{SERVER}}
                text(class = "sqlw-status__item") {{format!("search_path: {SEARCH_PATH}")}}
                text(class = "sqlw-status__item") {"UTF-8"}
            }
            text(class = "sqlw-status__caret") {{caret}}
        }
    }
}
