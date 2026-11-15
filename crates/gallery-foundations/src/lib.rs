//! Getting-started and foundations pages of the zgui gallery.
//!
//! Every example lives in its own file under `pages/<page>/examples`. A page shows the running
//! example beside the text of that same file, so the code a reader copies is the code that runs.

mod pages;
mod parts;

use gallery_kit::nav::PageEntry;

/// Every page of this crate.
#[must_use]
pub fn pages() -> Vec<PageEntry> {
    pages::all()
}
