use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::Kind;
use super::inbox::Inbox;

/// Which kinds of entry to show, and whether to show only unread ones. The checkbox items
/// stay open on select so several can be changed in one go.
#[component]
pub fn FilterMenu(inbox: Inbox) -> impl IntoView {
    let kind_items = move || {
        Kind::ALL
            .into_iter()
            .map(|kind| {
                let checked = Binding::controlled(
                    Signal::derive_local(move || inbox.kinds.with(|k| k.contains(&kind))),
                    move |on: bool| {
                        inbox.kinds.update(|kinds| {
                            kinds.retain(|k| *k != kind);
                            if on {
                                kinds.push(kind);
                            }
                        });
                    },
                );
                view! {
                    MenuCheckboxItem(checked = checked, close_on_select = false) {
                        Lucide(icon = kind.icon())
                        text {{kind.label()}}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };
    let active = move || inbox.filtered();

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "activity__filter",
                attr:data-active = move || active().then(|| "true".to_owned())
            ) {
                Lucide(icon = lucide::LIST_FILTER)
                "Filter"
            }
            DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                MenuLabel {"Show"}
                {kind_items()}
                MenuSeparator()
                MenuCheckboxItem(
                    checked = inbox.unread_only,
                    close_on_select = false,
                    class = "activity__unread-only"
                ) {
                    "Unread only"
                }
                MenuSeparator()
                MenuItem(on_select = UnsyncCallback::new(move |()| inbox.clear_filters())) {
                    "Reset filters"
                }
            }
        }
    }
}
