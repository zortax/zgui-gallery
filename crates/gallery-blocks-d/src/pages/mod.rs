//! The page registry of this crate.

mod api_client;
mod debugger;
mod docking_workspace;
mod git_client;
mod hex_editor;
mod log_console;
mod profiler;
mod sql_workbench;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "blocks/git-client",
            title: "Git Client",
            section: Section::Blocks,
            group: "Developer",
            summary: "A commit graph, staging lists, a diff view and a commit composer.",
            keywords: &[
                "git", "diff", "commits", "vcs", "staging", "branches", "merge", "fork",
            ],
            badge: None,
            render: git_client::render,
        },
        PageEntry {
            slug: "blocks/sql-workbench",
            title: "SQL Workbench",
            section: Section::Blocks,
            group: "Developer",
            summary: "A database explorer, SQL consoles, a virtualized result grid and query plans.",
            keywords: &[
                "database", "sql", "query", "postgres", "datagrip", "dbeaver", "explain", "grid",
            ],
            badge: None,
            render: sql_workbench::render,
        },
        PageEntry {
            slug: "blocks/api-client",
            title: "API Client",
            section: Section::Blocks,
            group: "Developer",
            summary: "Collections, environments, a key/value grid, a JSON body and a response viewer.",
            keywords: &[
                "http",
                "rest",
                "postman",
                "insomnia",
                "bruno",
                "request",
                "json",
                "curl",
                "environment",
            ],
            badge: None,
            render: api_client::render,
        },
        PageEntry {
            slug: "blocks/profiler",
            title: "Profiler",
            section: Section::Blocks,
            group: "Developer",
            summary: "Frame times, a zoomable flame chart per thread, statistics and a flame graph.",
            keywords: &[
                "flame graph",
                "flame chart",
                "tracy",
                "perfetto",
                "superluminal",
                "trace",
                "performance",
                "frame time",
                "canvas",
            ],
            badge: None,
            render: profiler::render,
        },
        PageEntry {
            slug: "blocks/log-console",
            title: "Log Console",
            section: Section::Blocks,
            group: "Developer",
            summary: "A streaming, filterable log with follow-tail and a detail pane.",
            keywords: &["logs", "journal", "journalctl", "syslog", "console", "tail"],
            badge: None,
            render: log_console::render,
        },
        PageEntry {
            slug: "blocks/debugger",
            title: "Debugger",
            section: Section::Blocks,
            group: "Developer",
            summary: "Breakpoints with conditions, stepping, a variables tree, watches and a debug console.",
            keywords: &[
                "debug",
                "breakpoints",
                "stack",
                "lldb",
                "step",
                "watch",
                "variables",
                "panic",
            ],
            badge: None,
            render: debugger::render,
        },
        PageEntry {
            slug: "blocks/hex-editor",
            title: "Hex Editor",
            section: Section::Blocks,
            group: "Developer",
            summary: "Hex and text columns, PNG structure bands, a data inspector and go-to.",
            keywords: &["hex", "binary", "bytes", "png", "inspector"],
            badge: None,
            render: hex_editor::render,
        },
        PageEntry {
            slug: "blocks/docking-workspace",
            title: "Docking Workspace",
            section: Section::Blocks,
            group: "Developer",
            summary: "Tabbed panels that split, float, maximise and pop out into windows, with layout presets.",
            keywords: &[
                "docking", "panels", "layout", "tabs", "split", "float", "window", "presets", "ide",
            ],
            badge: None,
            render: docking_workspace::render,
        },
    ]
}
