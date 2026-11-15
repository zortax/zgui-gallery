//! What is in Maya's home folder and on her USB drive: the folders, then every entry, one per
//! line, with its size and when it was last changed.

use super::files::{
    Art, BACKUPS, DOCUMENTS, Entry, FileKind, Folder, HOLIDAYS, HOME, PICTURES, REPORTS, Stamp,
    USB, art, at,
};

impl Entry {
    const fn recent(mut self) -> Self {
        self.recent = true;
        self
    }
}

const fn file(
    parent: usize,
    name: &'static str,
    kind: FileKind,
    size: u64,
    modified: Stamp,
) -> Entry {
    Entry {
        name,
        parent,
        kind,
        size,
        modified,
        opens: None,
        art: None,
        recent: false,
    }
}

const fn dir(parent: usize, name: &'static str, opens: usize, modified: Stamp) -> Entry {
    Entry {
        name,
        parent,
        kind: FileKind::Folder,
        size: 0,
        modified,
        opens: Some(opens),
        art: None,
        recent: false,
    }
}

const fn photo(parent: usize, name: &'static str, size: u64, modified: Stamp, art: Art) -> Entry {
    Entry {
        name,
        parent,
        kind: FileKind::Image,
        size,
        modified,
        opens: None,
        art: Some(art),
        recent: false,
    }
}

const KB: u64 = 1_000;
const MB: u64 = 1_000_000;
const GB: u64 = 1_000_000_000;

use FileKind as K;

#[rustfmt::skip]
pub const FOLDERS: &[Folder] = &[
    Folder { name: "Home", parent: None, path: "~" },
    Folder { name: "Desktop", parent: Some(HOME), path: "~/Desktop" },
    Folder { name: "Documents", parent: Some(HOME), path: "~/Documents" },
    Folder { name: "Downloads", parent: Some(HOME), path: "~/Downloads" },
    Folder { name: "Music", parent: Some(HOME), path: "~/Music" },
    Folder { name: "Pictures", parent: Some(HOME), path: "~/Pictures" },
    Folder { name: "Videos", parent: Some(HOME), path: "~/Videos" },
    Folder { name: "Projects", parent: Some(HOME), path: "~/Projects" },
    Folder { name: "Reports", parent: Some(DOCUMENTS), path: "~/Documents/Reports" },
    Folder { name: "Invoices", parent: Some(DOCUMENTS), path: "~/Documents/Invoices" },
    Folder { name: "Holidays 2026", parent: Some(PICTURES), path: "~/Pictures/Holidays 2026" },
    Folder { name: "MAYA-USB", parent: None, path: "/run/media/maya/MAYA-USB" },
    Folder { name: "Backups", parent: Some(USB), path: "/run/media/maya/MAYA-USB/Backups" },
    Folder { name: "zgui-gallery", parent: Some(7), path: "~/Projects/zgui-gallery" },
];

#[rustfmt::skip]
pub const ENTRIES: &[Entry] = &[
    // Home
    dir(HOME, "Desktop", 1, at(2026, 10, 16, 9, 41)),
    dir(HOME, "Documents", DOCUMENTS, at(2026, 10, 17, 9, 12)),
    dir(HOME, "Downloads", 3, at(2026, 10, 17, 8, 2)),
    dir(HOME, "Music", 4, at(2026, 9, 2, 21, 15)),
    dir(HOME, "Pictures", PICTURES, at(2026, 10, 12, 18, 30)),
    dir(HOME, "Videos", 6, at(2026, 10, 12, 19, 5)),
    dir(HOME, "Projects", 7, at(2026, 10, 15, 16, 48)),
    file(HOME, "notes.txt", K::Text, 2_140, at(2026, 10, 14, 7, 55)),
    file(HOME, "Shopping list.md", K::Markdown, 812, at(2026, 10, 16, 18, 20)),
    // Desktop
    file(1, "Boarding pass OSL–LIS.pdf", K::Pdf, 184 * KB, at(2026, 10, 9, 6, 30)),
    photo(1, "Screenshot 2026-10-16 at 09.41.22.png", 1_240 * KB, at(2026, 10, 16, 9, 41), art("#2b3245", "#1a1f2c", "#7aa2f7", true)),
    file(1, "Todo.md", K::Markdown, 1_408, at(2026, 10, 16, 20, 2)).recent(),
    photo(1, "Wallpaper draft.png", 3_400 * KB, at(2026, 10, 1, 14, 10), art("#f6b88f", "#5b3a6e", "#ffe9a8", true)),
    // Documents
    dir(DOCUMENTS, "Reports", REPORTS, at(2026, 10, 17, 9, 12)),
    dir(DOCUMENTS, "Invoices", 9, at(2026, 10, 3, 10, 0)),
    file(DOCUMENTS, "Budget 2026.ods", K::Spreadsheet, 48 * KB, at(2026, 10, 11, 17, 34))
    .recent(),
    file(DOCUMENTS, "Lease agreement.pdf", K::Pdf, 1_900 * KB, at(2026, 3, 2, 12, 5)),
    file(DOCUMENTS, "Meeting notes 2026-10-14.md", K::Markdown, 6_210, at(2026, 10, 14, 15, 40))
    .recent(),
    file(DOCUMENTS, "Resume — Maya Lindqvist.pdf", K::Pdf, 212 * KB, at(2026, 8, 19, 11, 22)),
    file(DOCUMENTS, "Trip itinerary.odt", K::Document, 38 * KB, at(2026, 6, 28, 22, 10)),
    file(DOCUMENTS, "Reading list.md", K::Markdown, 3_120, at(2026, 9, 21, 9, 3)),
    file(DOCUMENTS, "Tax return 2025.pdf", K::Pdf, 2_400 * KB, at(2026, 4, 30, 16, 45)),
    file(DOCUMENTS, "Wedding speech.odt", K::Document, 22 * KB, at(2025, 8, 9, 23, 58)),
    // Downloads
    file(3, "zgui-0.1.0.tar.gz", K::Archive, 2_310 * KB, at(2026, 10, 17, 8, 2)),
    file(3, "Inter-4.1.zip", K::Archive, 11_600 * KB, at(2026, 10, 7, 13, 26)),
    file(3, "invoice-1043.pdf", K::Pdf, 88 * KB, at(2026, 10, 2, 9, 14)),
    file(3, "lofoten-hiking-map.pdf", K::Pdf, 6_200 * KB, at(2026, 6, 30, 20, 41)),
    file(3, "firmware-v2.3.bin", K::Binary, 14_800 * KB, at(2026, 9, 12, 18, 9)),
    file(3, "Podcast — Episode 112.mp3", K::Audio, 48_300 * KB, at(2026, 10, 13, 7, 30)),
    photo(3, "IMG_4471.jpg", 2_900 * KB, at(2026, 10, 10, 12, 2), art("#9ec9e8", "#3f6b4a", "#fff4c2", false)),
    // Music
    file(4, "Morning birds.flac", K::Audio, 32_400 * KB, at(2026, 5, 18, 5, 52)),
    file(4, "Piano sketch 3.m4a", K::Audio, 4_100 * KB, at(2026, 9, 2, 21, 15)),
    file(4, "Focus.m3u", K::Text, 1_024, at(2026, 7, 4, 10, 0)),
    // Pictures
    dir(PICTURES, "Holidays 2026", HOLIDAYS, at(2026, 7, 21, 22, 40)),
    photo(PICTURES, "Studio portrait.jpg", 5_800 * KB, at(2026, 2, 14, 15, 30), art("#d9c7b8", "#6b5444", "#f3e3d3", false)),
    photo(PICTURES, "Ferns.jpg", 1_400 * KB, at(2026, 5, 3, 11, 12), art("#4d7a3a", "#1f3a1c", "#b5d98a", false)),
    photo(PICTURES, "Harbour at dusk.jpg", 6_100 * KB, at(2026, 10, 12, 18, 30), art("#4b3f72", "#1b2238", "#f59f6b", true))
    .recent(),
    photo(PICTURES, "Logo sketches.png", 820 * KB, at(2026, 9, 25, 10, 18), art("#f2efe6", "#c9c2b0", "#e2574c", true)),
    // Holidays 2026
    photo(HOLIDAYS, "Lofoten sunrise.jpg", 7_200 * KB, at(2026, 7, 14, 4, 51), art("#f7a072", "#2e4a62", "#ffe3a3", true)),
    photo(HOLIDAYS, "Reine fishing village.jpg", 6_800 * KB, at(2026, 7, 14, 10, 22), art("#8fb8de", "#c0392b", "#ffffff", true)),
    photo(HOLIDAYS, "Kayaks at Hamnøy.jpg", 5_900 * KB, at(2026, 7, 15, 13, 7), art("#76c7c0", "#e9c46a", "#fdfcdc", true)),
    photo(HOLIDAYS, "Midnight sun.jpg", 6_400 * KB, at(2026, 7, 15, 23, 58), art("#fca311", "#14213d", "#fff1c1", false)),
    photo(HOLIDAYS, "Northern lights.jpg", 4_900 * KB, at(2026, 7, 16, 1, 12), art("#0b3d2e", "#050d1a", "#5eead4", true)),
    photo(HOLIDAYS, "Lisbon tram 28.jpg", 5_100 * KB, at(2026, 7, 19, 16, 40), art("#f4d35e", "#ee964b", "#faf0ca", false)),
    photo(HOLIDAYS, "Alfama rooftops.jpg", 6_000 * KB, at(2026, 7, 20, 19, 2), art("#e07a5f", "#3d405b", "#f2cc8f", true)),
    photo(HOLIDAYS, "Pastéis de nata.jpg", 3_700 * KB, at(2026, 7, 20, 10, 15), art("#f6e7c1", "#a0522d", "#ffd166", true)),
    photo(HOLIDAYS, "Sintra fog.jpg", 4_400 * KB, at(2026, 7, 21, 8, 33), art("#b8c4bb", "#4a5d4f", "#e8ece9", false)),
    photo(HOLIDAYS, "Cabo da Roca.jpg", 5_500 * KB, at(2026, 7, 21, 18, 47), art("#89c2d9", "#2a6f97", "#fefae0", true)),
    // Videos
    file(6, "Drone — Reinebringen.mp4", K::Video, 412 * MB, at(2026, 7, 16, 12, 0)),
    file(6, "Birthday 2026.mov", K::Video, 1_240 * MB, at(2026, 3, 22, 20, 15)),
    file(6, "Screen recording 2026-10-12.webm", K::Video, 64 * MB, at(2026, 10, 12, 19, 5)),
    // Projects
    dir(7, "zgui-gallery", 13, at(2026, 10, 15, 16, 48)),
    file(7, "Brand guidelines.pdf", K::Pdf, 14_200 * KB, at(2026, 9, 25, 10, 30)),
    file(7, "Pitch — Northwind.odp", K::Presentation, 9_800 * KB, at(2026, 9, 29, 17, 2)),
    file(13, "Cargo.toml", K::Code, 1_930, at(2026, 10, 15, 16, 48)),
    file(13, "README.md", K::Markdown, 6_420, at(2026, 10, 15, 16, 40)),
    file(13, "CONTRIBUTING.md", K::Markdown, 9_810, at(2026, 10, 14, 11, 5)),
    file(13, "rustfmt.toml", K::Code, 16, at(2026, 9, 30, 9, 0)),
    // Reports
    file(REPORTS, "Q3 report.md", K::Markdown, 18_420, at(2026, 10, 17, 9, 12))
    .recent(),
    file(REPORTS, "Q3 report — draft 1.md", K::Markdown, 12_040, at(2026, 10, 3, 14, 26)),
    file(REPORTS, "Q2 report.md", K::Markdown, 16_930, at(2026, 7, 11, 10, 4)),
    file(REPORTS, "Q1 report.md", K::Markdown, 15_210, at(2026, 4, 9, 9, 47)),
    file(REPORTS, "Q3 revenue.ods", K::Spreadsheet, 96 * KB, at(2026, 10, 16, 17, 58))
    .recent(),
    file(REPORTS, "Board deck Q3.odp", K::Presentation, 4_800 * KB, at(2026, 10, 15, 11, 30))
    .recent(),
    file(REPORTS, "Customer survey.pdf", K::Pdf, 1_100 * KB, at(2026, 10, 2, 13, 0)),
    file(REPORTS, "Headcount plan.ods", K::Spreadsheet, 54 * KB, at(2026, 9, 28, 16, 12)),
    photo(REPORTS, "Revenue by region.png", 412 * KB, at(2026, 10, 16, 18, 3), art("#eef2f7", "#c7d2e3", "#3b82f6", true)),
    file(REPORTS, "Annual report 2025.pdf", K::Pdf, 8_700 * KB, at(2026, 3, 3, 9, 30)),
    // Invoices
    file(9, "Invoice 1041.pdf", K::Pdf, 86 * KB, at(2026, 8, 1, 9, 0)),
    file(9, "Invoice 1042.pdf", K::Pdf, 91 * KB, at(2026, 9, 1, 9, 0)),
    file(9, "Invoice 1043.pdf", K::Pdf, 88 * KB, at(2026, 10, 1, 9, 0)),
    file(9, "Receipts 2026.ods", K::Spreadsheet, 33 * KB, at(2026, 10, 3, 10, 0)),
    // MAYA-USB
    dir(USB, "Backups", BACKUPS, at(2026, 10, 17, 8, 10)),
    file(USB, "Photos 2025.zip", K::Archive, 3_900 * MB, at(2026, 1, 6, 19, 30)),
    file(USB, "Fedora-Workstation-41.iso", K::Binary, 2 * GB + 300 * MB, at(2025, 11, 2, 12, 0)),
    // Backups
    photo(BACKUPS, "Lofoten sunrise.jpg", 7_150 * KB, at(2026, 7, 14, 4, 51), art("#f7a072", "#2e4a62", "#ffe3a3", true)),
    file(BACKUPS, "Budget 2026.ods", K::Spreadsheet, 47 * KB, at(2026, 9, 30, 21, 0)),
    file(BACKUPS, "Contacts.vcf", K::Text, 18 * KB, at(2026, 9, 30, 21, 0)),
];
