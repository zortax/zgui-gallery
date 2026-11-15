use zgui::prelude::*;
use zgui::{component, view};

use super::plan_line::PlanLineProps;
use super::value::grouped;
use super::workbench::Workbench;

/// The plan of the last statement, as a tree: each node with its own cost and its subtree's on
/// one bar, so where the time goes is visible at a glance.
#[component]
pub fn PlanView(bench: Workbench) -> impl IntoView {
    let runner = bench.runner;
    let summary = move || {
        runner.plan.get().and_then(|rows| {
            let root = rows.first()?;
            Some(format!(
                "Estimated total cost {:.2} · {} rows · {} nodes",
                root.node.total,
                grouped(root.node.rows as usize),
                rows.len()
            ))
        })
    };
    let lines = move || {
        runner.plan.get().map(|rows| {
            rows.iter()
                .enumerate()
                .map(|(i, row)| view! { PlanLine(row = row.clone(), first = i == 0) }.into_view())
                .collect::<Vec<_>>()
        })
    };

    view! {
        column(class = "sqlw-plan sqlw-dim") {
            row(class = "sqlw-plan__head") {
                text(class = "sqlw-plan__summary") {{move || summary().unwrap_or_default()}}
                text(class = "sqlw-plan__legend sqlw-plan__legend--own") {"own cost"}
                text(class = "sqlw-plan__legend sqlw-plan__legend--whole") {"with children"}
            }
            box(class = "sqlw-plan__port") {
                column(class = "sqlw-plan__rows", a11y:role = {Role::Tree}, a11y:label = "Query plan") {
                    {lines}
                }
            }
        }
    }
}
