use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::tasks::Board;

/// The row under the table: how many are selected, the page size and the page controls.
#[component]
pub fn TablePagination() -> impl IntoView {
    let model = Board::current().model;
    let first = Signal::derive_local(move || model.page().index == 0);
    let last = Signal::derive_local(move || model.page().index + 1 >= model.page_count());
    let size = RwSignal::new_local(model.page().size.to_string());
    let resize = UnsyncCallback::new(move |next: String| {
        if let Ok(rows) = next.parse() {
            model.set_page_size(rows);
        }
    });

    view! {
        row(class = "tasks-pager") {
            text(class = "tasks-pager__selected") {{move || {
                format!("{} of {} row(s) selected.", model.selected_count(), model.total())
            }}}
            row(class = "tasks-pager__size") {
                text {"Rows per page"}
                Select(value = size, on_change = resize) {
                    SelectTrigger(size = SelectTriggerSize::Sm, a11y:label = "Rows per page") {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "10") {"10"}
                        SelectItem(value = "20") {"20"}
                        SelectItem(value = "50") {"50"}
                    }
                }
            }
            text(class = "tasks-pager__page") {{move || {
                format!("Page {} of {}", model.page().index + 1, model.page_count())
            }}}
            row(class = "tasks-pager__steps") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    disabled = first,
                    a11y:label = "First page",
                    on:click = move |_| model.go_to_page(0)
                ) { Lucide(icon = lucide::CHEVRONS_LEFT, size = IconSize::Sm) }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    disabled = first,
                    a11y:label = "Previous page",
                    on:click = move |_| model.previous_page()
                ) { Lucide(icon = lucide::CHEVRON_LEFT, size = IconSize::Sm) }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    disabled = last,
                    a11y:label = "Next page",
                    on:click = move |_| model.next_page()
                ) { Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm) }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    disabled = last,
                    a11y:label = "Last page",
                    on:click = move |_| model.go_to_page(usize::MAX)
                ) { Lucide(icon = lucide::CHEVRONS_RIGHT, size = IconSize::Sm) }
            }
        }
    }
}
