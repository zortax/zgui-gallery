use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::history_item::HistoryItemProps;
use super::workbench::Workbench;

/// The statements run in this session, newest first, in a popover under the toolbar. Choosing
/// one adds it to the active console, selected, ready for Ctrl+Enter.
#[component]
pub fn History(bench: Workbench) -> impl IntoView {
    let open = RwSignal::new_local(false);

    view! {
        Popover(open = open) {
            PopoverTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "sqlw-history") {
                Lucide(icon = lucide::HISTORY)
                "History"
            }
            PopoverContent(
                class = "sqlw-history__pop",
                placement = Placement::new(Side::Bottom, Align::Start)
            ) {
                HistoryList(bench = bench, open = open)
            }
        }
    }
}

/// Built inside the popover, so it is rebuilt each time the popover opens.
#[component]
fn HistoryList(bench: Workbench, open: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let entries = move || {
        let mut all = bench.runner.history.get();
        all.reverse();
        all
    };
    let count = move || format!("{} statements", bench.runner.history.with(Vec::len));

    view! {
        column(class = "sqlw-history__body") {
            row(class = "sqlw-history__head") {
                text(class = "sqlw-history__title") {"Query history"}
                text(class = "sqlw-history__count") {{count}}
            }
            column(class = "sqlw-history__list", a11y:role = {Role::List}) {
                for entry in move || entries(), key = |e: &super::runner::HistoryEntry| e.id {
                    HistoryItem(bench = bench, entry = entry, open = open)
                }
            }
        }
    }
}
