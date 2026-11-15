//! The zgui gallery: a component reference, a block library and a theme laboratory for zgui and
//! zgui-ui. The binary opens [`pages`] in the gallery shell.

use gallery_kit::nav::PageEntry;

/// Every page of every page crate.
#[must_use]
pub fn pages() -> Vec<PageEntry> {
    let mut all = Vec::new();
    all.extend(gallery_foundations::pages());
    all.extend(gallery_components_a::pages());
    all.extend(gallery_components_b::pages());
    all.extend(gallery_components_c::pages());
    all.extend(gallery_components_d::pages());
    all.extend(gallery_blocks_a::pages());
    all.extend(gallery_blocks_b::pages());
    all.extend(gallery_blocks_c::pages());
    all.extend(gallery_blocks_d::pages());
    all.extend(gallery_blocks_e::pages());
    all.extend(gallery_blocks_f::pages());
    all.extend(gallery_ecosystem::pages());
    all.extend(gallery_tools::pages());
    all
}
