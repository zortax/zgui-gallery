use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::tool_button::ToolButtonProps;
use super::tree_filter::TreeFilterProps;
use super::tree_list::TreeListProps;
use super::workbench::Workbench;

/// The database explorer: a heading, the filter, and the tree of schemas.
#[component]
pub fn Explorer(bench: Workbench) -> impl IntoView {
    let tree = bench.tree;
    let all_closed =
        Signal::derive_local(move || tree.filtering() || tree.open.with(|o| o.len() <= 1));

    view! {
        column(class = "sqlw-explorer") {
            row(class = "sqlw-pane-head") {
                text(class = "sqlw-pane-head__title") {"Database"}
                spacer()
                ToolButton(
                    tip = "Collapse all",
                    class = "sqlw-explorer__collapse",
                    size = ButtonSize::IconXs,
                    disabled = all_closed,
                    on_press = UnsyncCallback::new(move |()| tree.collapse_all())
                ) {
                    Lucide(icon = lucide::CHEVRONS_DOWN_UP)
                }
            }
            TreeFilter(tree = tree)
            TreeList(bench = bench)
        }
    }
}
