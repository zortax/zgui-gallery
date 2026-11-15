//! The page registry of this crate.

mod disk_partitioner;
mod document_reader;
mod keymap_editor;
mod knowledge_base;
mod spreadsheet;
mod transfers;
mod week_calendar;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "blocks/week-calendar",
            title: "Week Calendar",
            section: Section::Blocks,
            group: "Productivity",
            summary: "A week view with events you can create, move, resize and edit.",
            keywords: &["calendar", "events", "schedule", "week", "agenda", "drag"],
            badge: None,
            render: week_calendar::render,
        },
        PageEntry {
            slug: "blocks/spreadsheet",
            title: "Spreadsheet",
            section: Section::Blocks,
            group: "Productivity",
            summary: "A virtualized cell grid with formulas, selection and a fill handle.",
            keywords: &["excel", "cells", "formulas"],
            badge: None,
            render: spreadsheet::render,
        },
        PageEntry {
            slug: "blocks/document-reader",
            title: "Document Reader",
            section: Section::Blocks,
            group: "Productivity",
            summary: "A PDF reader with thumbnails, an outline, zoom, find, highlights and notes.",
            keywords: &[
                "pdf",
                "reader",
                "viewer",
                "zoom",
                "search",
                "annotations",
                "thumbnails",
            ],
            badge: None,
            render: document_reader::render,
        },
        PageEntry {
            slug: "blocks/knowledge-base",
            title: "Knowledge Base",
            section: Section::Blocks,
            group: "Productivity",
            summary: "Linked Markdown notes with a live preview, backlinks and a graph view.",
            keywords: &[
                "obsidian",
                "notes",
                "markdown",
                "wiki",
                "backlinks",
                "graph",
                "editor",
            ],
            badge: None,
            render: knowledge_base::render,
        },
        PageEntry {
            slug: "blocks/keymap-editor",
            title: "Keymap Editor",
            section: Section::Blocks,
            group: "System",
            summary: "A drawn keyboard and a list of keybindings to search, re-record and reset.",
            keywords: &["keyboard", "shortcuts", "keybindings"],
            badge: None,
            render: keymap_editor::render,
        },
        PageEntry {
            slug: "blocks/disk-partitioner",
            title: "Disk Partitioner",
            section: Section::Blocks,
            group: "System",
            summary: "A partition bar with draggable boundaries and an operation queue.",
            keywords: &[
                "gparted",
                "partitions",
                "disks",
                "resize",
                "format",
                "mount",
                "installer",
            ],
            badge: None,
            render: disk_partitioner::render,
        },
        PageEntry {
            slug: "blocks/transfers",
            title: "Transfers",
            section: Section::Blocks,
            group: "System",
            summary: "Downloads with progress, a pieces map, peers and files.",
            keywords: &["torrent", "downloads"],
            badge: None,
            render: transfers::render,
        },
    ]
}
