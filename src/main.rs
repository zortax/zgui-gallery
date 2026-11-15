//! Opens the gallery.

fn main() -> Result<(), zgui::Error> {
    gallery_shell::run(zgui_gallery::pages)
}
