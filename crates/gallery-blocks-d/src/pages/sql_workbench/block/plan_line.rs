use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::plan::PlanRow;
use super::value::grouped;

/// One node of the plan: its operation and details, indented under its parent, and on the
/// right its costs as figures and as a bar. The bar's pale part is the node with its children,
/// the strong part the node alone, both as shares of the whole plan.
#[component]
pub fn PlanLine(row: PlanRow, first: bool) -> impl IntoView {
    let node = row.node;
    let details = node
        .detail
        .iter()
        .map(|d| view! { text(class = "sqlw-pnode__detail") {{d.clone()}} }.into_view())
        .collect::<Vec<_>>();
    let whole = format!("{:.1}%", row.whole * 100.0);
    let own = format!("{:.1}%", row.own * 100.0);

    view! {
        row(
            class = "sqlw-pnode",
            var:--sqlw-depth = {row.depth.to_string()},
            a11y:role = {Role::TreeItem},
            a11y:label = {node.label.clone()}
        ) {
            column(class = "sqlw-pnode__op") {
                row(class = "sqlw-pnode__title") {
                    box(class = "sqlw-pnode__arrow", attr:data-root = {first.then(|| "true".to_owned())}) {
                        Lucide(icon = lucide::CORNER_DOWN_RIGHT, size = IconSize::Sm)
                    }
                    text(class = "sqlw-pnode__label") {{node.label.clone()}}
                }
                {details}
            }
            column(class = "sqlw-pnode__cost") {
                box(class = "sqlw-pnode__bar") {
                    box(class = "sqlw-pnode__whole", style:width = {Some(whole)})
                    box(class = "sqlw-pnode__own", style:width = {Some(own)})
                }
                row(class = "sqlw-pnode__figures") {
                    text {{format!("cost {:.2}..{:.2}", node.startup, node.total)}}
                    text {{format!("rows {}", grouped(node.rows as usize))}}
                    text {{format!("width {}", node.width)}}
                }
            }
        }
    }
}
