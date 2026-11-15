use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::glyph_panel::GlyphPanelProps;
use super::sample_panel::SamplePanelProps;
use super::waterfall_panel::WaterfallPanelProps;

/// The specimen's three views: the sample, the waterfall and the glyphs.
///
/// The panels are kept mounted and stacked in one cell, as large as the cell and no larger,
/// so switching tabs cross-fades and the area never changes size whatever a panel holds.
#[component]
pub fn Specimen(book: Book) -> impl IntoView {
    let setting = move || book.setting();

    view! {
        Tabs(value = book.tab, label = "Specimen", class = "fb-specimen") {
            row(class = "fb-specimen__bar") {
                TabsList(variant = TabsListVariant::Line, class = "fb-specimen__tabs") {
                    TabsTrigger(value = "sample") { Lucide(icon = lucide::TYPE_OUTLINE) "Sample" }
                    TabsTrigger(value = "waterfall") { Lucide(icon = lucide::ROWS_3) "Waterfall" }
                    TabsTrigger(value = "glyphs") { Lucide(icon = lucide::GRID_3X3) "Glyphs" }
                }
                spacer()
                text(class = "fb-specimen__setting") {{move || setting()}}
            }
            box(class = "fb-specimen__panels fb-stack") {
                TabsContent(value = "sample", keep_mounted = true, class = "fb-panel") {
                    SamplePanel(book = book)
                }
                TabsContent(value = "waterfall", keep_mounted = true, class = "fb-panel") {
                    WaterfallPanel(book = book)
                }
                TabsContent(value = "glyphs", keep_mounted = true, class = "fb-panel") {
                    GlyphPanel(book = book)
                }
            }
        }
    }
}
