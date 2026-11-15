use zgui::prelude::*;
use zgui::{component, view};

use super::addr::Addr;
use super::book::Book;
use super::data::workbook;
use super::formula_bar::FormulaBarProps;
use super::grid::GridProps;
use super::sheet_tabs::SheetTabsProps;
use super::status_bar::StatusBarProps;
use super::title_bar::TitleBarProps;
use super::toolbar::ToolbarProps;

/// A spreadsheet: a toolbar, the formula bar, a grid of a thousand rows, the sheet tabs and a
/// status bar.
#[component]
pub fn Spreadsheet() -> impl IntoView {
    install_stylesheet("block-spreadsheet", include_str!("block.css"));
    // Opens on the first quarter's total revenue, so the formula bar has a formula to show.
    let book = Book::new(workbook(), Addr::new(1, 8));

    view! {
        column(class = "sheet") {
            TitleBar()
            Toolbar(book = book)
            FormulaBar(book = book)
            Grid(book = book)
            SheetTabs(book = book)
            StatusBar(book = book)
        }
    }
}
