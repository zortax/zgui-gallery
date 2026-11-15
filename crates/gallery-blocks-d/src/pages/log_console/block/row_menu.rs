use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;
use super::copy::copy_line;
use super::scope::Scope;

/// The context menu of a log row. One menu serves the whole list: the row a secondary press
/// lands on selects itself first, so the menu acts on the selected line.
#[component]
pub fn RowMenu(console: Console) -> impl IntoView {
    let toasts = use_toaster();
    let act = move |action: fn(Console, u32, Option<ToastQueue>)| {
        UnsyncCallback::new(move |()| {
            if let Some(id) = console.selected.get_untracked() {
                action(console, id, toasts);
            }
        })
    };
    let unit = move || {
        console
            .selected_line()
            .map_or("this unit", |line| line.source().unit_name())
            .to_owned()
    };

    view! {
        MenuItem(on_select = act(copy_line), shortcut = "Ctrl+C") {
            Lucide(icon = lucide::COPY)
            "Copy line"
        }
        MenuItem(on_select = act(|console, id, _| {
            if let Some(line) = console.line(id) {
                console.set_scope(Scope::One(line.source));
            }
        })) {
            Lucide(icon = lucide::LIST_FILTER)
            text {{move || format!("Filter by {}", unit())}}
        }
        MenuSeparator()
        MenuItem(on_select = act(|console, id, _| console.show_around(id))) {
            Lucide(icon = lucide::HISTORY)
            "Show around this time"
        }
    }
}
