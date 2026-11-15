//! Block pages: creative tools and media production.
//!
//! Every block lives in its own folder under `pages/<block>/block`. A page shows the running
//! block beside the text of those same files, so the code a reader copies is the code that runs.

// Proving a wgpu handle `Send` (the video timeline's surface producer) walks a type chain deeper
// than the default limit of 128, which newer compilers report as a future error.
#![recursion_limit = "256"]

mod pages;

use gallery_kit::nav::PageEntry;

/// Every page of this crate.
#[must_use]
pub fn pages() -> Vec<PageEntry> {
    pages::all()
}
