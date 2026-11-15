//! Block pages: system utilities and desktop shell.
//!
//! Every block lives in its own folder under `pages/<block>/block`. A page shows the running
//! block beside the text of those same files, so the code a reader copies is the code that runs.

mod pages;

use gallery_kit::nav::PageEntry;

/// Every page of this crate.
#[must_use]
pub fn pages() -> Vec<PageEntry> {
    pages::all()
}
