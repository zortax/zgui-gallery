use super::emoji_data::{CATEGORIES, EMOJIS};

/// The grid's columns and its cells' pitch, in CSS pixels, as `block.css` sets them.
pub const COLUMNS: usize = 9;
pub const PITCH: f32 = 48.0;
pub const EMOJI_HEAD: f32 = 30.0;

/// Where every emoji and category heading of the grid goes for one query.
#[derive(Clone, Debug, PartialEq)]
pub struct EmojiLayout {
    /// By emoji index: its place, `(x, y)`.
    pub cells: Vec<Option<(f32, f32)>>,
    /// By category.
    pub heads: [Option<f32>; CATEGORIES.len()],
    /// The emoji shown, in reading order.
    pub order: Vec<usize>,
    /// For each of `order`: the grid line it is on, counted over every category, and its column.
    pub spots: Vec<(usize, usize)>,
    /// Where in `order` each shown category begins.
    pub starts: Vec<usize>,
    pub height: f32,
}

/// Lays the grid out: each category that has a match gets its heading and its rows of cells.
/// Emoji are found by a part of their name or shortcode, which is what people type for them.
pub fn arrange_emoji(query: &str) -> EmojiLayout {
    let query = query.trim().to_lowercase();
    let mut layout = EmojiLayout {
        cells: vec![None; EMOJIS.len()],
        heads: [None; CATEGORIES.len()],
        order: Vec::new(),
        spots: Vec::new(),
        starts: Vec::new(),
        height: 0.0,
    };
    let (mut y, mut line) = (0.0, 0);
    for category in 0..CATEGORIES.len() {
        let found: Vec<usize> = (0..EMOJIS.len())
            .filter(|i| EMOJIS[*i].category == category)
            .filter(|i| {
                let emoji = &EMOJIS[*i];
                emoji.name.to_lowercase().contains(&query) || emoji.code.contains(&query)
            })
            .collect();
        if found.is_empty() {
            continue;
        }
        layout.heads[category] = Some(y);
        y += EMOJI_HEAD;
        layout.starts.push(layout.order.len());
        for (n, index) in found.iter().enumerate() {
            let (r, c) = (n / COLUMNS, n % COLUMNS);
            layout.cells[*index] = Some((c as f32 * PITCH, y + r as f32 * PITCH));
            layout.order.push(*index);
            layout.spots.push((line + r, c));
        }
        let lines = found.len().div_ceil(COLUMNS);
        line += lines;
        y += lines as f32 * PITCH;
    }
    layout.height = y;
    layout
}
