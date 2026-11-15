//! The editor's documents, the printers and papers, the backup job and the credits.

/// A document open in the editor.
#[derive(Copy, Clone, Debug)]
pub struct Document {
    pub name: &'static str,
    pub folder: &'static str,
    /// Minutes since it was last saved; `None` when it has no unsaved changes.
    pub unsaved_for: Option<u32>,
}

pub const DOCUMENTS: &[Document] = &[
    Document {
        name: "Q3 report.md",
        folder: "~/Documents/Reports",
        unsaved_for: Some(12),
    },
    Document {
        name: "Board letter.md",
        folder: "~/Documents/Reports",
        unsaved_for: Some(41),
    },
    Document {
        name: "Hiring plan.md",
        folder: "~/Documents",
        unsaved_for: Some(3),
    },
    Document {
        name: "Roadmap 2027.md",
        folder: "~/Projects",
        unsaved_for: None,
    },
    Document {
        name: "Style guide.md",
        folder: "~/Projects",
        unsaved_for: None,
    },
];

/// The document in front, which Close, Print and Save As act on.
pub const CURRENT: usize = 0;

/// The current document's text, a line at a time, as the editor shows it.
pub const TEXT: &[&str] = &[
    "# Q3 report — Northwind Studio",
    "",
    "## Highlights",
    "",
    "- Revenue grew **18%** quarter on quarter, to €2.41M.",
    "- Inkwell 3.2 shipped on 9 September with focus mode and print layouts.",
    "- Churn fell to 1.9%, the lowest since we started measuring it.",
    "",
    "## What we learned",
    "",
    "Most of the growth came from teams of five to twenty. They found us through",
    "the template gallery, stayed for collaboration, and asked for one thing above",
    "all else: a print layout that matches what they see on screen.",
    "",
    "## Next quarter",
    "",
    "1. Offline sync for shared folders.",
    "2. A review mode for editors and translators.",
    "3. Hire two engineers for the Lisbon office.",
];

/// The line the caret is on, from 0: the editor's status bar says "Ln 5".
pub const CARET_LINE: usize = 4;

/// A printer the print dialog can send to.
#[derive(Copy, Clone, Debug)]
pub struct Printer {
    pub name: &'static str,
    pub location: &'static str,
    pub status: PrinterStatus,
    /// Whether it prints in colour; a black-and-white printer leaves Colour disabled.
    pub colour: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PrinterStatus {
    Ready,
    LowInk,
    Offline,
}

impl PrinterStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::LowInk => "Ready · Cyan ink low",
            Self::Offline => "Offline",
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::LowInk => "warn",
            Self::Offline => "off",
        }
    }
}

pub const PRINTERS: &[Printer] = &[
    Printer {
        name: "HP LaserJet Pro M404",
        location: "Office, second floor",
        status: PrinterStatus::Ready,
        colour: false,
    },
    Printer {
        name: "Canon PIXMA TS8350",
        location: "Studio",
        status: PrinterStatus::LowInk,
        colour: true,
    },
    Printer {
        name: "Brother HL-L2350DW",
        location: "Reception",
        status: PrinterStatus::Offline,
        colour: false,
    },
    Printer {
        name: "Print to File (PDF)",
        location: "~/Documents",
        status: PrinterStatus::Ready,
        colour: true,
    },
];

/// A paper size, in millimetres, portrait.
#[derive(Copy, Clone, Debug)]
pub struct Paper {
    pub name: &'static str,
    pub width: f32,
    pub height: f32,
}

pub const PAPERS: &[Paper] = &[
    Paper {
        name: "A4 (210 × 297 mm)",
        width: 210.0,
        height: 297.0,
    },
    Paper {
        name: "US Letter (8.5 × 11 in)",
        width: 215.9,
        height: 279.4,
    },
    Paper {
        name: "A5 (148 × 210 mm)",
        width: 148.0,
        height: 210.0,
    },
    Paper {
        name: "US Legal (8.5 × 14 in)",
        width: 215.9,
        height: 355.6,
    },
];

/// The margins on offer, in millimetres.
pub const MARGINS: &[(&str, f32)] = &[("Default", 20.0), ("Narrow", 10.0), ("None", 0.0)];

/// How many pages the current document prints to, and the page the caret is on.
pub const PAGE_COUNT: u32 = 6;
pub const CURRENT_PAGE: u32 = 2;

/// The backup the copy dialog shows: where from, where to, and how much.
pub const COPY_FROM: &str = "Pictures";
pub const COPY_TO: &str = "Backups";
pub const COPY_SOURCE: &str = "~/Pictures";
pub const COPY_DEVICE: &str = "MAYA-USB";
pub const COPY_TOTAL: u64 = 3_000;
/// The files done when the dialog opens, which is how far the backup has come.
pub const COPY_START: u64 = 1_204;
/// The average file, in bytes, which sets how fast the count moves at a given rate.
pub const COPY_AVERAGE: f64 = 1_230_000.0;

/// The files the backup reaches that `Backups` already has, at the count where it meets them.
pub const CONFLICTS: &[(u64, &str, u64, u64)] = &[
    (1_262, "Lofoten sunrise.jpg", 7_150_000, 7_410_000),
    (1_640, "Budget 2026.ods", 47_000, 48_000),
    (2_310, "Contacts.vcf", 18_000, 18_400),
];

/// The names the backup passes, a different one at every step.
pub const COPY_NAMES: &[&str] = &[
    "Holidays 2026/IMG_20260714_045112_HDR.jpg",
    "Holidays 2026/IMG_20260715_130744.jpg",
    "Holidays 2026/Kayaks at Hamnøy (edited, final, the one for the calendar).jpg",
    "Screenshots/Screenshot 2026-09-02 at 21.15.08.png",
    "Holidays 2026/VID_20260716_011204.mp4",
    "Logo sketches/round-3/northwind-mark-v7-outline.svg",
    "Holidays 2026/IMG_20260720_191530_PORTRAIT.jpg",
    "Scans/Passport and residence permit, both sides.pdf",
];

/// The About dialog's credits, by section.
pub const CREDITS: &[(&str, &[&str])] = &[
    (
        "Created by",
        &["Maya Lindqvist", "Tomás Arce", "Priya Raman"],
    ),
    ("Design", &["Jonas Weber", "Aiko Tanaka"]),
    (
        "Translated by",
        &[
            "Léa Moreau (French)",
            "Kenji Sato (Japanese)",
            "Marta Nowak (Polish)",
        ],
    ),
    ("Built with", &["zgui and zgui-ui", "Lucide icons"]),
];

pub const LICENSE: &[&str] = &[
    "This program is free software: you can redistribute it and/or modify it under the terms \
     of the GNU General Public License as published by the Free Software Foundation, either \
     version 3 of the License, or (at your option) any later version.",
    "This program is distributed in the hope that it will be useful, but WITHOUT ANY \
     WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A \
     PARTICULAR PURPOSE. See the GNU General Public License for more details.",
    "You should have received a copy of the GNU General Public License along with this \
     program. If not, see https://www.gnu.org/licenses/.",
    "The Inkwell name and feather mark are trademarks of Northwind Studio. The bundled \
     typefaces are licensed under the SIL Open Font License 1.1, and the icons under the \
     ISC license.",
];
