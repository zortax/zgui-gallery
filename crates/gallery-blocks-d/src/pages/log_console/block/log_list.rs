use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::{Console, ROW};
use super::keys::list_key;
use super::log_row::LogRowProps;
use super::no_lines::NoLinesProps;
use super::row_menu::RowMenuProps;
use super::tail_pill::TailPillProps;

/// The log itself: a column header, every line that passes the filters, and what floats over
/// them.
///
/// Only the rows on screen exist: `VirtualList` builds a row from its position as it scrolls in,
/// and a row reads which line it shows from the console, so lines arriving at the end build
/// rows at the end and change nothing above them. The list keeps its scrollbar gutter at all
/// times, so a filter that leaves three lines does not widen the rows.
#[component]
pub fn LogList(console: Console) -> impl IntoView {
    let count = Signal::derive_local(move || console.shown());
    let toasts = use_toaster();
    // The list keeps the focus while the arrows walk the lines, so the selected row is named to
    // a screen reader as the active descendant. A selected line scrolled out of the window has
    // no row, and then the list names nothing.
    let active = move || {
        let node = console.current_row.get().and_then(|row| row.get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        column(
            node_ref = console.list,
            class = "logcon-log",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Log",
            a11y:description = "Arrows move the selection, End follows the newest line, Escape clears",
            a11y:active_descendant = active,
            on:key_down = move |ev| {
                if list_key(console, toasts, ev) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            // The labels sit in boxes sized in the log's own `ch`, so the header columns line up
            // with the rows below even though the labels are set in another font.
            row(class = "logcon-head") {
                box(class = "logcon-head__time") { text(class = "logcon-head__label") {"Time"} }
                box(class = "logcon-head__level") { text(class = "logcon-head__label") {"Level"} }
                box(class = "logcon-head__source") { text(class = "logcon-head__label") {"Source"} }
                box(class = "logcon-head__message") { text(class = "logcon-head__label") {"Message"} }
            }
            box(class = "logcon-log__body") {
                ContextMenu {
                    ContextMenuTrigger(class = "logcon-log__area") {
                        VirtualList(
                            count = count,
                            row_size = ROW,
                            overscan = 8,
                            label = "Lines",
                            node_ref = console.port,
                            class = "logcon-rows",
                            on:scroll = move |ev| {
                                console.scrolled(ev.offset.y.0, ev.content_size.height.0, ev.scrollport.height.0);
                            },
                            row = move |index: usize| view! { LogRow(console = console, index = index) }
                        )
                    }
                    ContextMenuContent(class = "logcon-menu") {
                        RowMenu(console = console)
                    }
                }
                NoLines(console = console)
                TailPill(console = console)
            }
        }
    }
}
