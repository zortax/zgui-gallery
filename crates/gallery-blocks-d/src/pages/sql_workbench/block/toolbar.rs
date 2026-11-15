use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::catalog::{DATABASE, HOST, USER};
use super::history::HistoryProps;
use super::run_button::RunButtonProps;
use super::runner::Level;
use super::tool_button::ToolButtonProps;
use super::workbench::Workbench;

/// The connection, Run or Cancel, Explain, the history, and the transaction buttons.
#[component]
pub fn Toolbar(bench: Workbench) -> impl IntoView {
    let runner = bench.runner;
    let running = Signal::derive_local(move || runner.is_running());
    let settled = Signal::derive_local(move || {
        !runner.manual.get() || !runner.pending.get() || runner.is_running()
    });
    let finish = move |verb: &'static str| {
        UnsyncCallback::new(move |()| {
            runner.pending.set(false);
            runner.say(
                Level::Success,
                format!("{verb} completed in 3 ms"),
                None,
                None,
            );
        })
    };

    view! {
        row(class = "sqlw-toolbar") {
            row(class = "sqlw-conn") {
                box(class = "sqlw-conn__icon") { Lucide(icon = lucide::DATABASE) }
                column(class = "sqlw-conn__text") {
                    text(class = "sqlw-conn__name") {{DATABASE}}
                    text(class = "sqlw-conn__host") {{format!("{USER}@{HOST}")}}
                }
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "sqlw-toolbar__rule")
            RunButton(bench = bench)
            ToolButton(
                tip = "Explain the plan",
                keys = "Ctrl+Shift+E",
                class = "sqlw-explain",
                variant = ButtonVariant::Outline,
                disabled = running,
                on_press = UnsyncCallback::new(move |()| bench.run(true))
            ) {
                Lucide(icon = lucide::LIST_TREE)
                "Explain"
            }
            History(bench = bench)
            spacer()
            ButtonGroup(class = "sqlw-tx") {
                ToolButton(tip = "Commit", class = "sqlw-tx__commit", variant = ButtonVariant::Outline, disabled = settled, on_press = finish("COMMIT")) {
                    Lucide(icon = lucide::CIRCLE_CHECK)
                    "Commit"
                }
                ToolButton(tip = "Roll back", class = "sqlw-tx__rollback", variant = ButtonVariant::Outline, disabled = settled, on_press = finish("ROLLBACK")) {
                    Lucide(icon = lucide::UNDO_2)
                    "Rollback"
                }
            }
        }
    }
}
