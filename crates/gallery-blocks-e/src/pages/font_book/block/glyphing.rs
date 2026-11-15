use zgui::prelude::*;

use super::book::{Book, GlyphFilter};
use super::data::FAMILIES;
use super::unicode::{glyph, kind};

/// How many cells a row of the glyph grid holds.
pub const COLUMNS: usize = 8;

/// The glyph grid: what it lists, which glyph is picked, and copying it.
impl Book {
    /// The selected family's characters that the filter lets through, in code point order.
    pub fn glyphs(self) -> Vec<u32> {
        let filter = self.glyph_filter.get();
        FAMILIES[self.selected.get()]
            .repertoire
            .iter()
            .flat_map(|(first, last)| *first..=*last)
            .filter(|cp| match filter {
                GlyphFilter::All => true,
                GlyphFilter::Only(k) => kind(*cp) == k,
            })
            .collect()
    }

    pub fn filter_glyphs(self, filter: GlyphFilter) {
        self.glyph_filter.set(filter);
        self.peek.set(None);
    }

    pub fn pick_glyph(self, cp: u32) {
        self.glyph.set(Some(cp));
    }

    /// Moves the picked glyph `by` cells through `list`, staying inside it, and has the hover
    /// card follow. Answers the new cell's index.
    pub fn step_glyph(self, list: &[u32], by: isize) -> Option<usize> {
        let at = self
            .glyph
            .get_untracked()
            .and_then(|cp| list.iter().position(|c| *c == cp));
        let next = match at {
            Some(at) => at.saturating_add_signed(by).min(list.len().checked_sub(1)?),
            None => 0,
        };
        self.glyph.set(Some(*list.get(next)?));
        self.peek.set(Some(next));
        Some(next)
    }

    /// Picks the glyph and puts it on the clipboard.
    pub fn copy_glyph(self, cp: u32) {
        self.pick_glyph(cp);
        self.clipboard.with_value(|clipboard| {
            if let Some(clipboard) = clipboard {
                clipboard.set_text(ClipboardKind::Standard, glyph(cp));
            }
        });
        self.copies.update(|n| *n += 1);
    }
}
