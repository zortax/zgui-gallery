use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::export_menu::ExportMenuProps;
use super::messages::MessagesProps;
use super::plan_view::PlanViewProps;
use super::result_grid::ResultGridProps;
use super::result_summary::ResultSummaryProps;
use super::workbench::Workbench;

/// The results panel: Results, Messages and Plan over one pane, the last result's size and
/// time, export, and the progress track.
///
/// The three panels are kept mounted and stacked in the same grid cell; a tab cross-fades
/// them, so the grid keeps its scroll position and its selection while the messages are read.
/// The track under the tabs is always there: while a statement runs it animates, and the
/// panels under it dim but keep the last result.
#[component]
pub fn Results(bench: Workbench) -> impl IntoView {
    let runner = bench.runner;
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let unread = move || on(runner.unread.get());
    let opened = UnsyncCallback::new(move |panel: String| runner.show(&panel));

    view! {
        Tabs(
            value = runner.panel,
            on_change = opened,
            label = "Results",
            class = "sqlw-results",
            attr:data-running = move || on(runner.is_running())
        ) {
            TabsList(variant = TabsListVariant::Line, class = "sqlw-results__tabs") {
                TabsTrigger(value = "results", class = "sqlw-results__tab sqlw-results__tab--results") {
                    Lucide(icon = lucide::TABLE_2)
                    "Results"
                }
                TabsTrigger(value = "messages", class = "sqlw-results__tab sqlw-results__tab--messages") {
                    Lucide(icon = lucide::SQUARE_TERMINAL)
                    "Messages"
                    box(class = "sqlw-unread", attr:data-on = unread)
                }
                TabsTrigger(value = "plan", class = "sqlw-results__tab sqlw-results__tab--plan") {
                    Lucide(icon = lucide::LIST_TREE)
                    "Plan"
                }
            }
            row(class = "sqlw-results__tools") {
                ResultSummary(bench = bench)
                ExportMenu(bench = bench)
            }
            box(class = "sqlw-track", a11y:hidden = true) {
                box(class = "sqlw-track__bar")
            }
            TabsContent(value = "results", keep_mounted = true, class = "sqlw-panel") {
                ResultGrid(bench = bench)
            }
            TabsContent(value = "messages", keep_mounted = true, class = "sqlw-panel") {
                Messages(bench = bench)
            }
            TabsContent(value = "plan", keep_mounted = true, class = "sqlw-panel") {
                PlanView(bench = bench)
            }
        }
    }
}
