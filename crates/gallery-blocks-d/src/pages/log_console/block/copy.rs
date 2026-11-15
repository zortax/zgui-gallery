use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::console::Console;

/// Puts the line on the clipboard as `journalctl` prints it, and says so in a toast.
pub fn copy_line(console: Console, id: u32, toasts: Option<ToastQueue>) {
    let Some(line) = console.line(id) else {
        return;
    };
    if let Some(clipboard) = try_use_clipboard() {
        clipboard.set_text(ClipboardKind::Standard, line.short());
    }
    if let Some(toasts) = toasts {
        toasts.push(Toast::new("Line copied").kind(ToastKind::Success));
    }
}
