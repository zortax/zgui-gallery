use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::workbench::Workbench;

/// Run and Cancel, stacked in one cell: the cell is as wide as the wider of the two, and only
/// the one that applies is visible, so nothing after it moves when a statement starts or ends.
#[component]
pub fn RunButton(bench: Workbench) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let idle = move || on(!bench.runner.is_running());
    let busy = move || on(bench.runner.is_running());

    view! {
        box(class = "sqlw-swap sqlw-run") {
            Button(
                size = ButtonSize::Sm,
                class = "sqlw-swap__face sqlw-run__go",
                attr:data-on = idle,
                a11y:label = "Run statement",
                a11y:description = "Runs the selection, or the statement at the caret. Ctrl+Enter",
                on:click = move |_| bench.run(false)
            ) {
                Lucide(icon = lucide::PLAY)
                "Run"
                text(class = "sqlw-run__keys") {"Ctrl ↵"}
            }
            Button(
                size = ButtonSize::Sm,
                variant = ButtonVariant::Destructive,
                class = "sqlw-swap__face sqlw-run__stop",
                attr:data-on = busy,
                a11y:label = "Cancel statement",
                on:click = move |_| bench.cancel()
            ) {
                Lucide(icon = lucide::SQUARE)
                "Cancel"
            }
        }
    }
}
