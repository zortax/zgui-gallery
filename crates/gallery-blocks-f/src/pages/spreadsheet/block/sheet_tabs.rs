use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};

use super::book::Book;
use super::tool_button::ToolButtonProps;

/// The sheets of the workbook as tabs along the bottom. A new sheet is added after the last
/// tab, so the tabs already there stay where they are.
#[component]
pub fn SheetTabs(book: Book) -> impl IntoView {
    let tabs = move || {
        book.sheet_names()
            .into_iter()
            .enumerate()
            .collect::<Vec<_>>()
    };
    view! {
        row(class = "sheet-tabs") {
            ToolButton(
                label = "Add sheet",
                icon = lucide::PLUS,
                on_press = UnsyncCallback::new(move |()| book.add_sheet())
            )
            row(class = "sheet-tabs__list", a11y:role = {Role::TabList}, a11y:label = "Sheets") {
                for tab in move || tabs(), key = |tab: &(usize, String)| tab.clone() {
                    SheetTab(book = book, index = tab.0, name = tab.1)
                }
            }
        }
    }
}

#[component]
fn SheetTab(book: Book, index: usize, name: String) -> impl IntoView {
    let active = move || book.active.get() == index;
    view! {
        control(
            class = "sheet-tab",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Tab},
            a11y:label = name.clone(),
            attr:data-active = move || active().then(|| "true".to_owned()),
            on:click = move |_| book.open_sheet(index)
        ) {
            text(class = "sheet-tab__name") {{name.clone()}}
        }
    }
}
