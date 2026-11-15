//! The page registry of this crate.

mod editor;
mod flow;
mod ide;
mod terminal;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "ecosystem/editor",
            title: "zgui-editor",
            section: Section::Ecosystem,
            group: "",
            summary: "A tree-sitter code editor component, themed by CSS.",
            keywords: &["code", "editor", "syntax", "tree-sitter"],
            badge: None,
            render: editor::render,
        },
        PageEntry {
            slug: "ecosystem/terminal",
            title: "zgui-terminal",
            section: Section::Ecosystem,
            group: "",
            summary: "A terminal emulator component over a pty or any byte stream.",
            keywords: &["terminal", "shell", "pty", "console"],
            badge: None,
            render: terminal::render,
        },
        PageEntry {
            slug: "ecosystem/flow",
            title: "zgui-flow",
            section: Section::Ecosystem,
            group: "",
            summary: "Node graphs with custom nodes, edges, layout and a minimap.",
            keywords: &["graph", "nodes", "diagram", "xyflow"],
            badge: None,
            render: flow::render,
        },
        PageEntry {
            slug: "ecosystem/ide",
            title: "IDE Block",
            section: Section::Ecosystem,
            group: "",
            summary: "A file tree, editor tabs and a terminal panel.",
            keywords: &["ide", "workspace", "code"],
            badge: None,
            render: ide::render,
        },
    ]
}
