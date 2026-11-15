use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;
use super::copy::copy_line;
use super::entry_summary::EntrySummaryProps;
use super::field_table::FieldTableProps;
use super::line::grouped;
use super::scope::Scope;

/// The selected line in full: a summary on the left, every structured field on the right.
///
/// The pane is always there, and its size is the user's: with nothing selected it shows an
/// empty state in the same box, and its buttons are disabled rather than taken away.
#[component]
pub fn DetailPane(console: Console) -> impl IntoView {
    let toasts = use_toaster();
    let none = Signal::derive_local(move || console.selected.get().is_none());
    let place = move || match console.selected.get() {
        Some(id) => match console.position_of(id) {
            Some(at) => format!("Line {} of {}", grouped(at + 1), grouped(console.shown())),
            None => "Hidden by the filters".to_owned(),
        },
        None => "No line selected".to_owned(),
    };
    let with_selected = move |action: fn(Console, u32)| {
        move |_: &mut EventCx<'_, events::Click>| {
            if let Some(id) = console.selected.get_untracked() {
                action(console, id);
            }
        }
    };

    view! {
        column(class = "logcon-detail") {
            row(class = "logcon-pane-head logcon-detail__head") {
                text(class = "logcon-pane-head__title") {"Entry"}
                text(class = "logcon-pane-head__meta logcon-detail__place") {{move || place()}}
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "logcon-detail__copy",
                    disabled = none,
                    on:click = move |_| {
                        if let Some(id) = console.selected.get_untracked() {
                            copy_line(console, id, toasts);
                        }
                    }
                ) {
                    Lucide(icon = lucide::COPY)
                    "Copy"
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "logcon-detail__unit",
                    disabled = none,
                    on:click = with_selected(|console, id| {
                        if let Some(line) = console.line(id) {
                            console.set_scope(Scope::One(line.source));
                        }
                    })
                ) {
                    Lucide(icon = lucide::LIST_FILTER)
                    "Filter by unit"
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "logcon-detail__around",
                    disabled = none,
                    on:click = with_selected(Console::show_around)
                ) {
                    Lucide(icon = lucide::HISTORY)
                    "Show around"
                }
            }
            box(class = "logcon-detail__body") {
                if move || console.selected.get().is_some() {
                    row(class = "logcon-detail__entry") {
                        EntrySummary(console = console)
                        FieldTable(console = console)
                    }
                } else {
                    Empty(class = "logcon-detail__empty") {
                        EmptyHeader {
                            EmptyMedia(variant = EmptyMediaVariant::Icon) {
                                Lucide(icon = lucide::MOUSE_POINTER_CLICK)
                            }
                            EmptyTitle {"No line selected"}
                            EmptyDescription {"Select a line to see every field journald stored with it."}
                        }
                    }
                }
            }
        }
    }
}
