//! What a sheet stores: what was typed in each cell, and how the cell looks.

use std::collections::HashMap;

use super::addr::{Addr, COLS};

/// How a number is written.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum NumberKind {
    /// As few digits as say it.
    #[default]
    General,
    /// `1,234.50`
    Number,
    /// `$1,235`
    Currency,
    /// `6.5%`
    Percent,
}

impl NumberKind {
    pub const ALL: [NumberKind; 4] = [
        NumberKind::General,
        NumberKind::Number,
        NumberKind::Currency,
        NumberKind::Percent,
    ];

    pub fn key(self) -> &'static str {
        match self {
            NumberKind::General => "general",
            NumberKind::Number => "number",
            NumberKind::Currency => "currency",
            NumberKind::Percent => "percent",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            NumberKind::General => "General",
            NumberKind::Number => "Number",
            NumberKind::Currency => "Currency",
            NumberKind::Percent => "Percent",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|kind| kind.key() == key)
            .unwrap_or_default()
    }

    /// The decimals a cell gets when it is switched to this format.
    pub fn default_decimals(self) -> u8 {
        match self {
            NumberKind::General | NumberKind::Currency => 0,
            NumberKind::Number => 2,
            NumberKind::Percent => 1,
        }
    }
}

/// Where text sits in its cell. `Auto` puts numbers right and text left.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Align {
    #[default]
    Auto,
    Left,
    Center,
    Right,
}

impl Align {
    pub fn key(self) -> &'static str {
        match self {
            Align::Auto => "auto",
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
        }
    }
}

/// A cell's background. Each one is mixed from a theme colour, so it reads in every theme.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Fill {
    #[default]
    None,
    Grey,
    Yellow,
    Green,
    Blue,
    Purple,
    Red,
}

impl Fill {
    pub const ALL: [Fill; 7] = [
        Fill::None,
        Fill::Grey,
        Fill::Yellow,
        Fill::Green,
        Fill::Blue,
        Fill::Purple,
        Fill::Red,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Fill::None => "none",
            Fill::Grey => "grey",
            Fill::Yellow => "yellow",
            Fill::Green => "green",
            Fill::Blue => "blue",
            Fill::Purple => "purple",
            Fill::Red => "red",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Fill::None => "No fill",
            Fill::Grey => "Grey",
            Fill::Yellow => "Yellow",
            Fill::Green => "Green",
            Fill::Blue => "Blue",
            Fill::Purple => "Purple",
            Fill::Red => "Red",
        }
    }
}

/// How a cell looks. Nothing here changes a row's height: bold and italic are the same size
/// as regular text, and a cell is as wide as its column whatever it holds.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub align: Align,
    pub fill: Fill,
    pub kind: NumberKind,
    pub decimals: u8,
}

impl Style {
    pub const PLAIN: Style = Style {
        bold: false,
        italic: false,
        align: Align::Auto,
        fill: Fill::None,
        kind: NumberKind::General,
        decimals: 0,
    };

    pub const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }

    pub const fn italic(self) -> Self {
        Self {
            italic: true,
            ..self
        }
    }

    pub const fn align(self, align: Align) -> Self {
        Self { align, ..self }
    }

    pub const fn fill(self, fill: Fill) -> Self {
        Self { fill, ..self }
    }

    pub const fn format(self, kind: NumberKind, decimals: u8) -> Self {
        Self {
            kind,
            decimals,
            ..self
        }
    }
}

/// One cell: what was typed (a formula starts with `=`) and its style.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Cell {
    pub input: String,
    pub style: Style,
}

/// One sheet of the workbook. Only cells that hold something or have a style are stored.
#[derive(Clone, PartialEq, Debug)]
pub struct SheetData {
    pub name: String,
    pub cells: HashMap<Addr, Cell>,
}

impl SheetData {
    pub fn input(&self, at: Addr) -> &str {
        self.cells.get(&at).map_or("", |c| c.input.as_str())
    }

    pub fn style(&self, at: Addr) -> Style {
        self.cells.get(&at).map(|c| c.style).unwrap_or_default()
    }

    /// Writes a cell, and forgets it again once it is empty and plain.
    pub fn put(&mut self, at: Addr, cell: Cell) {
        if cell.input.is_empty() && cell.style == Style::PLAIN {
            self.cells.remove(&at);
        } else {
            self.cells.insert(at, cell);
        }
    }
}

/// The width every column starts at, in CSS pixels.
pub const DEFAULT_WIDTH: f32 = 96.0;

/// One width per column.
pub type Widths = [f32; COLS as usize];
