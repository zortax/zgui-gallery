//! Where a cell is: `B4`, and rectangles of cells: `B4:D9`.

/// Columns `A` to `Z`.
pub const COLS: u16 = 26;
/// Rows `1` to `1000`.
pub const ROWS: u32 = 1000;

/// One cell, counted from zero: `A1` is column 0, row 0.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default)]
pub struct Addr {
    pub col: u16,
    pub row: u32,
}

impl Addr {
    pub const fn new(col: u16, row: u32) -> Self {
        Self { col, row }
    }

    /// Reads `B4` (any case). `None` for anything else, or for a cell outside the sheet.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let letters = text.bytes().take_while(u8::is_ascii_alphabetic).count();
        let (col, row) = text.split_at(letters);
        let col = col_index(col)?;
        let row: u32 = row.parse().ok()?;
        (1..=ROWS).contains(&row).then(|| Self::new(col, row - 1))
    }

    /// `B4`.
    pub fn name(self) -> String {
        format!("{}{}", col_name(self.col), self.row + 1)
    }

    /// The cell `dc` columns and `dr` rows away, kept inside the sheet.
    pub fn step(self, dc: i32, dr: i32) -> Self {
        let col = (i32::from(self.col) + dc).clamp(0, i32::from(COLS) - 1);
        let row = (i64::from(self.row) + i64::from(dr)).clamp(0, i64::from(ROWS) - 1);
        Self::new(col as u16, row as u32)
    }
}

/// `A` for 0, `Z` for 25.
pub fn col_name(col: u16) -> String {
    char::from(b'A' + col as u8).to_string()
}

/// `0` for `A`. Columns past `Z` do not exist on this sheet.
pub fn col_index(letters: &str) -> Option<u16> {
    match letters.as_bytes() {
        [c] if c.is_ascii_alphabetic() => Some(u16::from(c.to_ascii_uppercase() - b'A')),
        _ => None,
    }
}

/// A rectangle of cells, from its top-left to its bottom-right corner, both included.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Area {
    pub from: Addr,
    pub to: Addr,
}

impl Area {
    /// The rectangle with `a` and `b` at opposite corners, whichever way round they are.
    pub fn spanning(a: Addr, b: Addr) -> Self {
        Self {
            from: Addr::new(a.col.min(b.col), a.row.min(b.row)),
            to: Addr::new(a.col.max(b.col), a.row.max(b.row)),
        }
    }

    pub fn contains(self, at: Addr) -> bool {
        (self.from.col..=self.to.col).contains(&at.col)
            && (self.from.row..=self.to.row).contains(&at.row)
    }

    pub fn has_col(self, col: u16) -> bool {
        (self.from.col..=self.to.col).contains(&col)
    }

    pub fn has_row(self, row: u32) -> bool {
        (self.from.row..=self.to.row).contains(&row)
    }

    pub fn width(self) -> u16 {
        self.to.col - self.from.col + 1
    }

    pub fn height(self) -> u32 {
        self.to.row - self.from.row + 1
    }

    pub fn is_cell(self) -> bool {
        self.from == self.to
    }

    /// Whether it runs the whole height of the sheet, as a column selection does.
    pub fn is_full_height(self) -> bool {
        self.from.row == 0 && self.to.row == ROWS - 1
    }

    /// Whether it runs the whole width of the sheet, as a row selection does.
    pub fn is_full_width(self) -> bool {
        self.from.col == 0 && self.to.col == COLS - 1
    }

    /// Every cell, row by row.
    pub fn cells(self) -> impl Iterator<Item = Addr> {
        (self.from.row..=self.to.row)
            .flat_map(move |row| (self.from.col..=self.to.col).map(move |col| Addr::new(col, row)))
    }
}
