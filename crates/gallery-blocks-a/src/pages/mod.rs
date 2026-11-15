//! The page registry of this crate.

mod app_shell;
mod authentication;
mod dashboard;
mod mail;
mod pricing;
mod settings_app;
mod shopping_cart;
mod tasks;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "blocks/shopping-cart",
            title: "Shopping Cart",
            section: Section::Blocks,
            group: "Commerce",
            summary: "A product grid, a cart sheet, quantity steppers and a checkout summary.",
            keywords: &["shop", "store", "checkout"],
            badge: None,
            render: shopping_cart::render,
        },
        PageEntry {
            slug: "blocks/app-shell",
            title: "App Shell & Navbar",
            section: Section::Blocks,
            group: "Application",
            summary: "A top navbar with a mega menu, search, notifications and an account menu.",
            keywords: &["navbar", "header", "layout"],
            badge: None,
            render: app_shell::render,
        },
        PageEntry {
            slug: "blocks/dashboard",
            title: "Analytics Dashboard",
            section: Section::Blocks,
            group: "Application",
            summary: "KPI cards, charts, a date range and a table of recent orders.",
            keywords: &["analytics", "charts", "admin"],
            badge: None,
            render: dashboard::render,
        },
        PageEntry {
            slug: "blocks/mail",
            title: "Mail Client",
            section: Section::Blocks,
            group: "Application",
            summary: "A three-pane mail client with folders, a message list and a reader.",
            keywords: &["email", "inbox"],
            badge: None,
            render: mail::render,
        },
        PageEntry {
            slug: "blocks/tasks",
            title: "Task Table",
            section: Section::Blocks,
            group: "Application",
            summary: "A task table with filters, statuses and row actions.",
            keywords: &["todo", "issues", "table"],
            badge: None,
            render: tasks::render,
        },
        PageEntry {
            slug: "blocks/authentication",
            title: "Authentication",
            section: Section::Blocks,
            group: "Forms",
            summary: "Sign-in and sign-up forms with validation and a one-time code step.",
            keywords: &["login", "signup", "otp"],
            badge: None,
            render: authentication::render,
        },
        PageEntry {
            slug: "blocks/settings",
            title: "Settings App",
            section: Section::Blocks,
            group: "Forms",
            summary: "Profile, notifications, appearance and a danger zone.",
            keywords: &["preferences", "account"],
            badge: None,
            render: settings_app::render,
        },
        PageEntry {
            slug: "blocks/pricing",
            title: "Pricing",
            section: Section::Blocks,
            group: "Marketing",
            summary: "Plans with a billing toggle and a feature comparison.",
            keywords: &["plans", "subscription"],
            badge: None,
            render: pricing::render,
        },
    ]
}
