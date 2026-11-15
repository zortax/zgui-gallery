use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::{Book, GlyphFilter};
use super::glyph_grid::GlyphGridProps;
use super::unicode::Kind;

/// The glyph repertoire: a filter by kind of character, how many there are, and the grid.
#[component]
pub fn GlyphPanel(book: Book) -> impl IntoView {
    let list = Memo::new(move |_| book.glyphs());
    let value = Binding::controlled(
        Signal::derive_local(move || vec![filter_value(book.glyph_filter.get()).to_owned()]),
        move |on: Vec<String>| {
            if let Some(v) = on.first() {
                book.filter_glyphs(filter_of(v));
            }
        },
    );
    let count = move || match list.with(Vec::len) {
        1 => "1 glyph".to_owned(),
        n => format!("{n} glyphs"),
    };

    view! {
        column(class = "fb-glyph-panel") {
            row(class = "fb-glyph-panel__bar") {
                ToggleGroup(value = value, size = ToggleSize::Sm, spacing = 1.0, label = "Show", class = "fb-glyph-panel__filter") {
                    ToggleGroupItem(value = "all") {"All"}
                    ToggleGroupItem(value = "letters") {"Letters"}
                    ToggleGroupItem(value = "figures") {"Figures"}
                    ToggleGroupItem(value = "punctuation") {"Punctuation"}
                    ToggleGroupItem(value = "symbols") {"Symbols"}
                }
                spacer()
                text(class = "fb-glyph-panel__count", a11y:live = zgui::vocab::Live::Polite) {{move || count()}}
            }
            GlyphGrid(book = book, list = list)
        }
    }
}

fn filter_value(filter: GlyphFilter) -> &'static str {
    match filter {
        GlyphFilter::All => "all",
        GlyphFilter::Only(Kind::Letter) => "letters",
        GlyphFilter::Only(Kind::Figure) => "figures",
        GlyphFilter::Only(Kind::Punctuation) => "punctuation",
        GlyphFilter::Only(Kind::Symbol) => "symbols",
    }
}

fn filter_of(value: &str) -> GlyphFilter {
    match value {
        "letters" => GlyphFilter::Only(Kind::Letter),
        "figures" => GlyphFilter::Only(Kind::Figure),
        "punctuation" => GlyphFilter::Only(Kind::Punctuation),
        "symbols" => GlyphFilter::Only(Kind::Symbol),
        _ => GlyphFilter::All,
    }
}
