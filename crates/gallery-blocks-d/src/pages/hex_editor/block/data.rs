//! The file the editor opens, and the structure template that names every part of it.

use std::sync::LazyLock;

use super::png::build_png;
use super::template::parse;

/// The name shown in the toolbar.
pub const FILE_NAME: &str = "launcher-icon.png";
/// Where the file lives, for the toolbar's tooltip line.
pub const FILE_PATH: &str = "~/Projects/orbit/assets/icons/launcher-icon.png";
/// Bytes per row of the grid.
pub const ROW_BYTES: usize = 16;

/// The file as it is on disk. Edits happen on a copy; this is what "modified" compares against.
pub static ORIGINAL: LazyLock<Vec<u8>> = LazyLock::new(build_png);

/// The template: one node per chunk, each with its fields.
pub static TEMPLATE: LazyLock<Vec<Node>> = LazyLock::new(|| parse(&ORIGINAL));

/// Which family of chunk a byte belongs to. Each has its own colour band.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Band {
    Signature,
    Header,
    Ancillary,
    Data,
    End,
}

impl Band {
    pub fn key(self) -> &'static str {
        match self {
            Band::Signature => "signature",
            Band::Header => "header",
            Band::Ancillary => "ancillary",
            Band::Data => "data",
            Band::End => "end",
        }
    }
}

/// Which part of a chunk a byte is: the band is drawn stronger on the type and fainter on the CRC.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Part {
    Magic,
    Length,
    Kind,
    Body,
    Crc,
}

impl Part {
    pub fn key(self) -> &'static str {
        match self {
            Part::Magic => "magic",
            Part::Length => "length",
            Part::Kind => "type",
            Part::Body => "body",
            Part::Crc => "crc",
        }
    }
}

/// One entry of the structure tree: a chunk, or a field of one.
#[derive(Clone, PartialEq, Debug)]
pub struct Node {
    pub id: u32,
    pub name: String,
    /// What the bytes say, decoded: `32 px`, `RGBA`, `0x6D9A1C2F`.
    pub value: String,
    pub start: usize,
    pub len: usize,
    pub band: Band,
    pub part: Part,
    pub children: Vec<Node>,
}

impl Node {
    pub fn end(&self) -> usize {
        self.start + self.len
    }

    pub fn contains(&self, offset: usize) -> bool {
        offset >= self.start && offset < self.end()
    }
}

/// The band and part of the byte at `offset`, from the template.
pub fn band_at(offset: usize) -> Option<(Band, Part)> {
    let chunk = TEMPLATE.iter().find(|n| n.contains(offset))?;
    let part = chunk
        .children
        .iter()
        .find(|n| n.contains(offset))
        .map_or(chunk.part, |field| field.part);
    Some((chunk.band, part))
}

/// The deepest template node holding `offset`, as `(chunk, field)` names.
pub fn location(offset: usize) -> Option<(String, Option<String>)> {
    let chunk = TEMPLATE.iter().find(|n| n.contains(offset))?;
    let field = chunk
        .children
        .iter()
        .find(|n| n.contains(offset))
        .map(|f| f.name.clone());
    Some((chunk.name.clone(), field))
}
