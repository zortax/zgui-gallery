use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::history::HistoryEntry;
use super::history_item::HistoryItemProps;
use super::workspace::Workspace;

/// The requests sent in this session, newest first, in a popover under the request line.
/// Choosing one puts it back in its tab as it was sent, with the response it got.
#[component]
pub fn HistoryPopover(ws: Workspace) -> impl IntoView {
    let open = RwSignal::new_local(false);

    view! {
        Popover(open = open) {
            PopoverTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "apic-history") {
                Lucide(icon = lucide::HISTORY)
                "History"
            }
            PopoverContent(class = "apic-history__pop", placement = Placement::new(Side::Bottom, Align::End)) {
                HistoryList(ws = ws, open = open)
            }
        }
    }
}

/// Built inside the popover, so it is rebuilt each time the popover opens.
#[component]
fn HistoryList(ws: Workspace, open: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let entries = move || {
        let mut all = ws.history.entries.get();
        all.reverse();
        all
    };
    let count = move || {
        let n = ws.history.entries.with(Vec::len);
        format!("{n} {}", if n == 1 { "request" } else { "requests" })
    };

    view! {
        column(class = "apic-history__body") {
            row(class = "apic-history__head") {
                text(class = "apic-history__title") {"History"}
                text(class = "apic-history__count") {{count}}
            }
            column(class = "apic-history__list", a11y:role = {Role::List}) {
                for entry in move || entries(), key = |e: &HistoryEntry| e.id {
                    HistoryItem(ws = ws, entry = entry, open = open)
                }
            }
        }
    }
}
