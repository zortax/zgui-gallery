use zgui::prelude::*;
use zgui::{component, view};

use super::partitioner::Partitioner;
use super::run::{LineKind, LogLine};

/// The details of Apply: each operation, its steps and the commands they run, appended as they
/// start. The log scrolls inside a box of fixed height that always keeps its scrollbar's room,
/// and follows the newest line.
#[component]
pub fn LogView(parts: Partitioner) -> impl IntoView {
    let run = parts.run;
    let kind = |line: &LogLine| match line.kind {
        LineKind::Op => "op",
        LineKind::Step => "step",
        LineKind::Command => "command",
        LineKind::Done => "done",
    };

    view! {
        column(class = "dpart-log") {
            text(class = "dpart-log__heading") {"Details"}
            scroll(
                class = "dpart-log__port",
                node_ref = run.log_port,
                a11y:role = {Role::Log},
                a11y:label = "Details"
            ) {
                for line in move || run.log.get(), key = |l: &LogLine| l.id {
                    box(class = "dpart-log__line", attr:data-kind = {Some(kind(&line).to_owned())}) {
                        {line.text.clone()}
                    }
                }
            }
        }
    }
}
