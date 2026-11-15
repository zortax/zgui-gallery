use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::compare_panel::ComparePanelProps;
use super::family_header::FamilyHeaderProps;
use super::family_list::FamilyListProps;
use super::info_panel::InfoPanelProps;
use super::sidebar::SidebarProps;
use super::specimen::SpecimenProps;
use super::status_bar::StatusBarProps;
use super::style_bar::StyleBarProps;
use super::title_bar::TitleBarProps;

/// A font manager: collections, a searchable family list, a specimen with a sample, a
/// waterfall and the glyph repertoire, a compare mode, and what each family is.
#[component]
pub fn FontBook() -> impl IntoView {
    install_stylesheet("block-font-book", include_str!("block.css"));
    let book = Book::new();

    // The face is handed down as custom properties, so every preview in the main view (the
    // sample input, the specimen, the glyphs, the figures) is set from one place, and a
    // compare lane overrides only the family.
    view! {
        column(class = "fb") {
            TitleBar(book = book)
            row(class = "fb__body") {
                Sidebar(book = book)
                FamilyList(book = book)
                column(
                    class = "fb-main",
                    var:--fb-family = move || Some(book.spec().stack.to_owned()),
                    var:--fb-weight = move || Some(book.weight.get().to_string()),
                    var:--fb-slant = move || Some(if book.italic_shown() { "italic" } else { "normal" }.to_owned()),
                    var:--fb-size = move || Some(format!("{}px", book.size.get())),
                    var:--fb-leading = move || Some(format!("{:.2}", book.leading.get())),
                    var:--fb-tracking = move || Some(format!("{:.2}em", book.tracking.get())),
                    var:--fb-features = move || Some(book.feature_settings())
                ) {
                    FamilyHeader(book = book)
                    StyleBar(book = book)
                    // The specimen and compare mode share one cell and cross-fade. Compare mode is
                    // mounted over the specimen while it is on, and through its exit.
                    box(class = "fb-stage fb-stack") {
                        box(
                            class = "fb-stage__specimen",
                            attr:data-shown = move || Some((!book.comparing.get()).to_string())
                        ) {
                            Specimen(book = book)
                        }
                        ComparePanel(book = book)
                    }
                    InfoPanel(book = book)
                }
            }
            StatusBar(book = book)
        }
    }
}
