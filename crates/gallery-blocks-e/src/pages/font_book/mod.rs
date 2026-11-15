//! The Font Book block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::font_book::FontBookProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/font_book.rs",
    "block/book.rs",
    "block/styling.rs",
    "block/glyphing.rs",
    "block/fuzzy.rs",
    "block/title_bar.rs",
    "block/sidebar.rs",
    "block/search_field.rs",
    "block/collection_item.rs",
    "block/family_list.rs",
    "block/family_row.rs",
    "block/family_name.rs",
    "block/family_header.rs",
    "block/install_slot.rs",
    "block/style_bar.rs",
    "block/size_field.rs",
    "block/weight_picker.rs",
    "block/tune_slider.rs",
    "block/specimen.rs",
    "block/sample_panel.rs",
    "block/waterfall_panel.rs",
    "block/glyph_panel.rs",
    "block/glyph_grid.rs",
    "block/glyph_cell.rs",
    "block/glyph_card.rs",
    "block/compare_panel.rs",
    "block/compare_lane.rs",
    "block/info_panel.rs",
    "block/about_card.rs",
    "block/feature_card.rs",
    "block/feature_chip.rs",
    "block/figures_card.rs",
    "block/status_bar.rs",
    "block/unicode.rs",
    "block/data.rs",
    "block/repertoire.rs",
    "block/glyph_names.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Font Book",
            lead = "A font manager with collections, fuzzy search, a specimen with an editable \
                    sample, a waterfall, a glyph grid and a compare mode.",
            trail = vec!["Blocks", "Creative"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                FontBook()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "virtual-list") {"Virtual List"}
                    PageLink(to = "toast") {"Toast"}
                }
                Prose(text = "The glyph grid builds only the rows in view with `Virtualize`.")
            }
        }
    }
}
