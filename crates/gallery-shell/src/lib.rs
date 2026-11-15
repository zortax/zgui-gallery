//! The window around the gallery's pages: the frame with client-side decorations, the title bar,
//! the navigation sidebar, the page host, the table of contents and the command palette.
//!
//! The shell knows no page. It takes the registry as a prop, so the full gallery and a page
//! crate's own screenshot example open the same window over different page sets.

mod persist;
mod shell;

use std::rc::Rc;

use gallery_kit::nav::{PageEntry, Section};

pub use persist::Startup;
pub use shell::{Gallery, GalleryProps};

/// The window's default width, in CSS pixels.
pub const WIDTH: f32 = 1480.0;
/// The window's default height, in CSS pixels.
pub const HEIGHT: f32 = 940.0;

/// The shell's own style sheets, in cascade order.
pub const SHEETS: &[&str] = &[
    include_str!("../css/base.css"),
    include_str!("../css/shell.css"),
];

/// Orders a registry for the sidebar: by section, and inside the components alphabetically by
/// group, then by title.
#[must_use]
pub fn order(mut pages: Vec<PageEntry>) -> Rc<[PageEntry]> {
    pages.sort_by(|a, b| {
        a.section.cmp(&b.section).then_with(|| {
            if a.section == Section::Components {
                a.group.cmp(b.group).then_with(|| a.title.cmp(b.title))
            } else {
                core::cmp::Ordering::Equal
            }
        })
    });
    pages.into()
}

/// Opens the gallery over `pages` in a window. The binary and every page crate's `open` example
/// start here.
///
/// # Errors
///
/// Fails when the window or the graphics device cannot be created.
pub fn run(pages: fn() -> Vec<PageEntry>) -> Result<(), zgui::Error> {
    use zgui::prelude::*;
    use zgui::view;

    let startup = Startup::load();
    let mut app = app()
        .with_application_id("dev.zgui.Gallery")
        .with_title("zgui gallery")
        .with_size(WIDTH, HEIGHT)
        .with_min_size(760.0, 520.0)
        .with_decorations(Decorations::None)
        .with_transparent(true)
        .with_fonts(gallery_kit::theme::gallery_fonts());
    for sheet in SHEETS {
        app = app.with_stylesheet(*sheet);
    }
    app.run(move || view! { Gallery(startup = startup.clone(), pages = order(pages())) })
}
