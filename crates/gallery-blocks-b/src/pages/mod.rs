//! The page registry of this crate.

mod activity;
mod booking;
mod chat;
mod file_explorer;
mod kanban;
mod music_player;
mod onboarding;
mod profile;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "blocks/chat",
            title: "Chat",
            section: Section::Blocks,
            group: "Application",
            summary: "A messenger with conversations, bubbles and a composer.",
            keywords: &["messages", "messenger"],
            badge: None,
            render: chat::render,
        },
        PageEntry {
            slug: "blocks/kanban",
            title: "Kanban Board",
            section: Section::Blocks,
            group: "Application",
            summary: "Columns of cards moved between stages.",
            keywords: &["board", "trello", "cards"],
            badge: None,
            render: kanban::render,
        },
        PageEntry {
            slug: "blocks/file-explorer",
            title: "File Explorer",
            section: Section::Blocks,
            group: "Application",
            summary: "A folder tree, a breadcrumb and a grid or list of files.",
            keywords: &["files", "tree", "finder"],
            badge: None,
            render: file_explorer::render,
        },
        PageEntry {
            slug: "blocks/booking",
            title: "Booking",
            section: Section::Blocks,
            group: "Forms",
            summary: "Pick dates and a time slot, then review the booking.",
            keywords: &["calendar", "reservation"],
            badge: None,
            render: booking::render,
        },
        PageEntry {
            slug: "blocks/music-player",
            title: "Music Player",
            section: Section::Blocks,
            group: "Media",
            summary: "Albums, a queue and transport controls with a scrubber.",
            keywords: &["audio", "spotify", "media"],
            badge: None,
            render: music_player::render,
        },
        PageEntry {
            slug: "blocks/onboarding",
            title: "Onboarding Wizard",
            section: Section::Blocks,
            group: "Forms",
            summary: "A multi-step setup flow with validation and progress.",
            keywords: &["wizard", "steps", "stepper"],
            badge: None,
            render: onboarding::render,
        },
        PageEntry {
            slug: "blocks/activity",
            title: "Notifications & Activity",
            section: Section::Blocks,
            group: "Application",
            summary: "A filterable activity feed with empty states.",
            keywords: &["feed", "notifications", "timeline"],
            badge: None,
            render: activity::render,
        },
        PageEntry {
            slug: "blocks/profile",
            title: "Profile Cards",
            section: Section::Blocks,
            group: "Marketing",
            summary: "Profile and team cards with hover cards and stats.",
            keywords: &["team", "user", "social"],
            badge: None,
            render: profile::render,
        },
    ]
}
