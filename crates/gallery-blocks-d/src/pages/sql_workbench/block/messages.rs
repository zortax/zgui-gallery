use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::message_row::MessageRowProps;
use super::runner::Message;
use super::workbench::Workbench;

/// The console output: one line per statement run, with errors, hints and where they point.
///
/// New lines are appended at the bottom and the list scrolls to them, as a console does. It
/// keeps its scrollbar gutter at all times, so the first long error does not narrow the lines.
#[component]
pub fn Messages(bench: Workbench) -> impl IntoView {
    let runner = bench.runner;
    let port = runner.messages_port;
    // The scroll is carried out after the next layout, so the line just added is counted.
    let follow = RenderEffect::new(move |_: Option<()>| {
        runner.messages.with(Vec::len);
        let end = zgui::geom::Point::new(zgui::geom::DevicePx(0.0), zgui::geom::DevicePx(1.0e9));
        port.scroll_to(ScrollTarget::Offset(end), ScrollBehavior::Instant);
    });
    on_cleanup_local(move || drop(follow));

    view! {
        box(node_ref = port, class = "sqlw-messages sqlw-dim", a11y:role = {Role::Log}, a11y:label = "Messages") {
            column(class = "sqlw-messages__list") {
                for message in move || runner.messages.get(), key = |m: &Message| m.id {
                    MessageRow(bench = bench, message = message)
                }
            }
        }
    }
}
