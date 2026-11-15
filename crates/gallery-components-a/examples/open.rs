//! Opens the gallery with only this crate's pages.

fn main() -> Result<(), zgui::Error> {
    gallery_shell::run(gallery_components_a::pages)
}
