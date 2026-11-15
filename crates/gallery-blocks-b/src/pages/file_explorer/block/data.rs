use gallery_kit::icons::lucide;

/// What an entry is, which decides its icon, its colour and its description.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Folder,
    Image,
    Document,
    Pdf,
    Spreadsheet,
    Code,
    Archive,
    Video,
    Audio,
}

impl Kind {
    pub const fn icon(self) -> &'static str {
        match self {
            Kind::Folder => lucide::FOLDER,
            Kind::Image => lucide::FILE_IMAGE,
            Kind::Document => lucide::FILE_TEXT,
            Kind::Pdf => lucide::FILE_TEXT,
            Kind::Spreadsheet => lucide::FILE_SPREADSHEET,
            Kind::Code => lucide::FILE_CODE,
            Kind::Archive => lucide::FILE_ARCHIVE,
            Kind::Video => lucide::FILE_VIDEO_CAMERA,
            Kind::Audio => lucide::FILE_MUSIC,
        }
    }

    /// The name CSS picks the colour by.
    pub const fn key(self) -> &'static str {
        match self {
            Kind::Folder => "folder",
            Kind::Image => "image",
            Kind::Document => "document",
            Kind::Pdf => "pdf",
            Kind::Spreadsheet => "sheet",
            Kind::Code => "code",
            Kind::Archive => "archive",
            Kind::Video => "video",
            Kind::Audio => "audio",
        }
    }

    pub const fn describe(self) -> &'static str {
        match self {
            Kind::Folder => "Folder",
            Kind::Image => "Image",
            Kind::Document => "Document",
            Kind::Pdf => "PDF document",
            Kind::Spreadsheet => "Spreadsheet",
            Kind::Code => "Source code",
            Kind::Archive => "Archive",
            Kind::Video => "Video",
            Kind::Audio => "Audio",
        }
    }
}

/// A file or a folder. Folders hold the entries whose `parent` is their id.
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub id: u32,
    pub parent: Option<u32>,
    pub name: String,
    pub kind: Kind,
    /// In bytes; folders add up what they hold.
    pub size: u64,
    pub modified: &'static str,
}

impl Entry {
    pub fn is_folder(&self) -> bool {
        self.kind == Kind::Folder
    }
}

/// `1_340_000` becomes `1.3 MB`.
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1000.0;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if value < 10.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.0} {}", UNITS[unit])
    }
}

/// The folder the explorer opens in.
pub const START: u32 = 20;

/// One entry as the table below writes it: id, parent, name, kind, size in bytes, modified.
type Row = (u32, Option<u32>, &'static str, Kind, u64, &'static str);

/// The tree the explorer opens with.
pub fn entries() -> Vec<Entry> {
    use Kind::*;
    let rows: &[Row] = &[
        (1, None, "Home", Folder, 0, "Today"),
        // Documents
        (10, Some(1), "Documents", Folder, 0, "Yesterday"),
        (11, Some(10), "Contracts", Folder, 0, "Sep 30"),
        (12, Some(11), "Acme MSA 2026.pdf", Pdf, 412_000, "Sep 30"),
        (13, Some(11), "NDA – Northwind.pdf", Pdf, 188_000, "Aug 12"),
        (14, Some(10), "Invoices", Folder, 0, "Oct 2"),
        (15, Some(14), "INV-2026-031.pdf", Pdf, 96_000, "Oct 2"),
        (16, Some(14), "INV-2026-030.pdf", Pdf, 94_000, "Sep 1"),
        (17, Some(10), "Q3 report.docx", Document, 1_240_000, "Oct 9"),
        (
            18,
            Some(10),
            "Budget 2027.xlsx",
            Spreadsheet,
            380_000,
            "Yesterday",
        ),
        // Projects
        (19, Some(1), "Projects", Folder, 0, "Today"),
        (20, Some(19), "website-relaunch", Folder, 0, "Today"),
        (21, Some(20), "assets", Folder, 0, "Today"),
        (22, Some(21), "hero@2x.png", Image, 2_840_000, "Today"),
        (23, Some(21), "og-card.png", Image, 640_000, "Oct 11"),
        (24, Some(21), "logo.svg", Image, 6_200, "Sep 18"),
        (25, Some(20), "src", Folder, 0, "Today"),
        (26, Some(25), "main.rs", Code, 4_800, "Today"),
        (27, Some(25), "routes.rs", Code, 12_400, "Yesterday"),
        (28, Some(25), "styles.css", Code, 9_100, "Oct 12"),
        (29, Some(20), "docs", Folder, 0, "Oct 10"),
        (30, Some(29), "architecture.md", Document, 18_000, "Oct 10"),
        (31, Some(20), "README.md", Document, 7_400, "Oct 13"),
        (32, Some(20), "Cargo.toml", Code, 1_200, "Oct 13"),
        (33, Some(20), "launch-plan.pdf", Pdf, 1_820_000, "Oct 8"),
        (34, Some(20), "kpis.xlsx", Spreadsheet, 220_000, "Oct 7"),
        (35, Some(20), "product-demo.mp4", Video, 48_600_000, "Oct 6"),
        (36, Some(20), "press-kit.zip", Archive, 12_300_000, "Oct 3"),
        (37, Some(20), "jingle.wav", Audio, 3_900_000, "Sep 29"),
        (40, Some(19), "mobile-app", Folder, 0, "Oct 1"),
        (41, Some(40), "screens.fig", Image, 22_000_000, "Oct 1"),
        (42, Some(40), "release-notes.md", Document, 3_100, "Sep 27"),
        // Design
        (50, Some(1), "Design", Folder, 0, "Oct 11"),
        (51, Some(50), "Logos", Folder, 0, "Sep 18"),
        (52, Some(51), "logo-dark.png", Image, 84_000, "Sep 18"),
        (53, Some(51), "logo-light.png", Image, 82_000, "Sep 18"),
        (
            54,
            Some(50),
            "Brand guidelines.pdf",
            Pdf,
            8_400_000,
            "Oct 11",
        ),
        // Photos
        (60, Some(1), "Photos", Folder, 0, "Sep 24"),
        (61, Some(60), "Lisbon 2026", Folder, 0, "Sep 24"),
        (62, Some(61), "tram-28.jpg", Image, 4_100_000, "Sep 22"),
        (63, Some(61), "alfama.jpg", Image, 3_600_000, "Sep 22"),
        (64, Some(60), "Screenshots", Folder, 0, "Oct 12"),
        (
            65,
            Some(64),
            "Screenshot 2026-10-12.png",
            Image,
            920_000,
            "Oct 12",
        ),
        // Downloads
        (70, Some(1), "Downloads", Folder, 0, "Oct 13"),
        (71, Some(70), "fonts.zip", Archive, 5_200_000, "Oct 13"),
        (72, Some(70), "keynote.mp4", Video, 186_000_000, "Oct 4"),
    ];
    rows.iter()
        .map(|&(id, parent, name, kind, size, modified)| Entry {
            id,
            parent,
            name: name.to_owned(),
            kind,
            size,
            modified,
        })
        .collect()
}
