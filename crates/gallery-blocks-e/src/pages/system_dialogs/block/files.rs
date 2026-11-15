//! The home folder the file chooser browses: folders, files, and the places that lead to them.

use gallery_kit::icons::lucide;

pub use super::home_folder::{ENTRIES, FOLDERS};

/// What a file is, which decides its icon, its preview and the filters that keep it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    Folder,
    Markdown,
    Text,
    Document,
    Spreadsheet,
    Presentation,
    Pdf,
    Image,
    Audio,
    Video,
    Archive,
    Code,
    Binary,
}

impl FileKind {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Folder => lucide::FOLDER,
            Self::Markdown | Self::Text => lucide::FILE_TEXT,
            Self::Document => lucide::FILE_PEN_LINE,
            Self::Spreadsheet => lucide::FILE_SPREADSHEET,
            Self::Presentation => lucide::PRESENTATION,
            Self::Pdf => lucide::FILE_TYPE,
            Self::Image => lucide::FILE_IMAGE,
            Self::Audio => lucide::FILE_MUSIC,
            Self::Video => lucide::FILM,
            Self::Archive => lucide::FILE_ARCHIVE,
            Self::Code => lucide::FILE_CODE,
            Self::Binary => lucide::FILE,
        }
    }

    /// The colour family of its icon, as `block.css` names it.
    pub fn tint(self) -> &'static str {
        match self {
            Self::Folder => "folder",
            Self::Markdown | Self::Text | Self::Document => "text",
            Self::Spreadsheet => "sheet",
            Self::Presentation => "slides",
            Self::Pdf => "pdf",
            Self::Image => "image",
            Self::Audio | Self::Video => "media",
            Self::Archive | Self::Binary => "archive",
            Self::Code => "code",
        }
    }

    pub fn is_image(self) -> bool {
        self == Self::Image
    }

    /// Whether the Documents filter keeps it.
    pub fn is_document(self) -> bool {
        matches!(
            self,
            Self::Markdown
                | Self::Text
                | Self::Document
                | Self::Spreadsheet
                | Self::Presentation
                | Self::Pdf
        )
    }
}

/// A moment, to the minute. Ordered by its fields, so it sorts as time does.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

pub const fn at(year: u16, month: u8, day: u8, hour: u8, minute: u8) -> Stamp {
    Stamp {
        year,
        month,
        day,
        hour,
        minute,
    }
}

/// The picture an image preview draws: a sky, a sun and a ridge, in the photo's own colours.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Art {
    pub sky: &'static str,
    pub ground: &'static str,
    pub sun: &'static str,
    pub width: u32,
    pub height: u32,
}

pub(super) const fn art(
    sky: &'static str,
    ground: &'static str,
    sun: &'static str,
    landscape: bool,
) -> Art {
    let (width, height) = if landscape {
        (4032, 3024)
    } else {
        (3024, 4032)
    };
    Art {
        sky,
        ground,
        sun,
        width,
        height,
    }
}

/// A folder: its name, the folder it is in, and how the location field writes it.
#[derive(Copy, Clone, Debug)]
pub struct Folder {
    pub name: &'static str,
    pub parent: Option<usize>,
    pub path: &'static str,
}

pub const HOME: usize = 0;
pub const DOCUMENTS: usize = 2;
pub const PICTURES: usize = 5;
pub const REPORTS: usize = 8;
pub const HOLIDAYS: usize = 10;
pub const USB: usize = 11;
pub const BACKUPS: usize = 12;

/// One file or folder.
#[derive(Copy, Clone, Debug)]
pub struct Entry {
    pub name: &'static str,
    /// The folder it is in.
    pub parent: usize,
    pub kind: FileKind,
    /// In bytes; a folder counts its entries instead.
    pub size: u64,
    pub modified: Stamp,
    /// The folder this entry opens, for a folder.
    pub opens: Option<usize>,
    pub art: Option<Art>,
    /// Whether it is listed under Recent.
    pub recent: bool,
}

/// A row of the places sidebar.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Recent,
    Folder(usize),
}

/// The sidebar's places, in order, with their icons; the device comes last, under a rule.
pub const PLACES: &[(Place, &str, &str)] = &[
    (Place::Recent, "Recent", lucide::CLOCK),
    (Place::Folder(HOME), "Home", lucide::HOUSE),
    (Place::Folder(1), "Desktop", lucide::MONITOR),
    (Place::Folder(DOCUMENTS), "Documents", lucide::FILE_TEXT),
    (Place::Folder(3), "Downloads", lucide::DOWNLOAD),
    (Place::Folder(4), "Music", lucide::MUSIC),
    (Place::Folder(PICTURES), "Pictures", lucide::IMAGE),
    (Place::Folder(6), "Videos", lucide::FILM),
];

/// The removable drive, with its capacity.
pub const DEVICE: (Place, &str, &str) = (Place::Folder(USB), "MAYA-USB", lucide::USB);
pub const DEVICE_FREE: &str = "18.2 GB free of 32 GB";
