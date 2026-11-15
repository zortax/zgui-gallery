//! Exporting: a sprite sheet summary and the palette as hex codes, both to the clipboard.

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::data::{FILE, PALETTE_NAME};
use super::sprite::SIZE;
use super::studio::Studio;

impl Studio {
    /// Exports the frames side by side as one sheet: a summary of the sheet goes to the
    /// clipboard, and a toast says so.
    pub fn export_png(self) {
        let (frames, layers) = self.sprite.with_untracked(|s| {
            (
                s.frames.len(),
                s.layers.iter().filter(|l| l.visible).count(),
            )
        });
        let name = FILE.replace(".ase", ".png");
        let fps = self.play.fps.get_untracked();
        let summary = format!(
            "{name}: {w} × {SIZE} px sheet, {frames} frames of {SIZE} × {SIZE} at {fps:.0} fps, \
             {layers} visible layers merged, {PALETTE_NAME} palette",
            w = SIZE * frames,
        );
        self.copy(summary);
        self.toast(
            format!("Exported {name}"),
            format!(
                "{frames} frames · {} × {SIZE} sheet · summary copied",
                SIZE * frames
            ),
        );
    }

    /// Copies the palette as one `#RRGGBB` code a line, the way palette files list them.
    pub fn copy_palette(self) {
        let codes: Vec<String> = self
            .sprite
            .with_untracked(|s| s.palette.iter().map(|c| c.hex()).collect());
        let count = codes.len();
        self.copy(codes.join("\n"));
        self.toast(
            "Copied the palette".to_owned(),
            format!("{count} hex codes are on the clipboard."),
        );
    }

    fn copy(self, text: String) {
        if let Some(clipboard) = self.clipboard.get_value() {
            clipboard.set_text(ClipboardKind::Standard, text);
        }
    }

    fn toast(self, title: String, description: String) {
        if let Some(toasts) = self.toasts {
            toasts.push(
                Toast::new(title)
                    .description(description)
                    .kind(ToastKind::Success),
            );
        }
    }
}
