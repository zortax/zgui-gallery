//! The page registry of this crate.

mod desktop_environment;
mod disk_usage;
mod font_book;
mod launcher;
mod password_vault;
mod quick_settings;
mod system_dialogs;
mod system_monitor;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "blocks/system-monitor",
            title: "System Monitor",
            section: Section::Blocks,
            group: "System",
            summary: "A process table that re-sorts live, and resource graphs.",
            keywords: &["processes", "task manager", "cpu"],
            badge: None,
            render: system_monitor::render,
        },
        PageEntry {
            slug: "blocks/disk-usage",
            title: "Disk Usage",
            section: Section::Blocks,
            group: "System",
            summary: "A treemap and sunburst with drill-down and a cleanup collector.",
            keywords: &[
                "treemap",
                "sunburst",
                "storage",
                "disk space",
                "baobab",
                "daisydisk",
            ],
            badge: None,
            render: disk_usage::render,
        },
        PageEntry {
            slug: "blocks/quick-settings",
            title: "Quick Settings",
            section: Section::Blocks,
            group: "System",
            summary: "A control-centre flyout with tiles, sliders and sub-pages.",
            keywords: &[
                "control center",
                "tray",
                "wifi",
                "bluetooth",
                "notifications",
            ],
            badge: None,
            render: quick_settings::render,
        },
        PageEntry {
            slug: "blocks/launcher",
            title: "Launcher",
            section: Section::Blocks,
            group: "System",
            summary: "A keyboard-driven launcher with results, a preview and actions.",
            keywords: &[
                "raycast",
                "spotlight",
                "krunner",
                "search",
                "calculator",
                "emoji",
                "clipboard",
            ],
            badge: None,
            render: launcher::render,
        },
        PageEntry {
            slug: "blocks/password-vault",
            title: "Password Vault",
            section: Section::Blocks,
            group: "System",
            summary: "Vaults, items, a password generator and one-time codes.",
            keywords: &["passwords", "1password", "keepass", "totp"],
            badge: None,
            render: password_vault::render,
        },
        PageEntry {
            slug: "blocks/desktop-environment",
            title: "Desktop Environment",
            section: Section::Blocks,
            group: "Desktop",
            summary: "A desktop with a panel, a magnifying dock, movable windows and an overview.",
            keywords: &[
                "desktop",
                "windows",
                "dock",
                "shell",
                "window manager",
                "overview",
                "alt+tab",
                "gnome",
                "macos",
            ],
            badge: None,
            render: desktop_environment::render,
        },
        PageEntry {
            slug: "blocks/system-dialogs",
            title: "System Dialogs",
            section: Section::Blocks,
            group: "Desktop",
            summary: "A file chooser, a print dialog, copy progress and unsaved-changes alerts.",
            keywords: &[
                "dialogs",
                "file chooser",
                "open",
                "save as",
                "print",
                "print preview",
                "copy progress",
                "unsaved changes",
                "about",
                "windows",
            ],
            badge: None,
            render: system_dialogs::render,
        },
        PageEntry {
            slug: "blocks/font-book",
            title: "Font Book",
            section: Section::Blocks,
            group: "Creative",
            summary: "A font manager with specimens, a waterfall, a glyph grid and a compare mode.",
            keywords: &[
                "fonts",
                "typography",
                "glyphs",
                "specimen",
                "waterfall",
                "font manager",
                "opentype",
            ],
            badge: None,
            render: font_book::render,
        },
    ]
}
