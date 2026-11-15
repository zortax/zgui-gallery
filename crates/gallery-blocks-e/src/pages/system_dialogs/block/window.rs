use gallery_kit::theme::GalleryThemeProviderProps; // gallery:hide
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::dialog_body::DialogBodyProps;
use super::dialogs::Dialogs;
use super::kind::{Kind, Place};

/// Showing a dialog in a real window of its own.
impl Dialogs {
    /// Opens `kind` in a window the size it has in the page. The window has no title bar of
    /// the desktop's: the dialog's own header bar is the title bar, and dragging its title
    /// moves the window. Closing it from the desktop counts as Cancel.
    pub(super) fn open_window(self, kind: Kind) {
        let Some(windows) = self.windows.get_value() else {
            return;
        };
        let (width, height) = kind.window_size();
        let options = WindowOptions::new(kind.title())
            .with_size(width, height)
            .with_min_size(width.min(640.0), height.min(420.0))
            .with_resizable(kind.resizable())
            .with_decorations(Decorations::NoTitleBar)
            .on_close_request(move || {
                // The window is going anyway; forgetting the handle first keeps `cancel`
                // from closing it a second time.
                self.window.set_value(None);
                self.cancel(kind);
                CloseResponse::Close
            });
        let theme = self.theme; // gallery:hide
        let handle = windows.open(options, move || {
            let dialog = view! { DialogWindow(dialogs = self, kind = kind) };
            // gallery:hide-start
            if let Some(state) = theme {
                return AnyView::new(view! { GalleryThemeProvider(state = state) { {dialog} } });
            }
            // gallery:hide-end
            AnyView::new(dialog)
        });
        self.window.set_value(Some(handle));
    }

    pub(super) fn close_window(self) {
        if let Some(handle) = self.window.get_value() {
            self.window.set_value(None);
            handle.close();
        }
        self.windowed.set(false);
    }
}

/// The view of a dialog's own window: the same dialog the page shows, filling the window.
///
/// A new window has none of the sheets the first one installed, so its view installs the
/// block's own; Escape cancels here as it does in the page.
#[component]
pub fn DialogWindow(dialogs: Dialogs, kind: Kind) -> impl IntoView {
    install_stylesheet("block-system-dialogs", include_str!("block.css"));
    // A window opens with nothing focused. A window shortcut routes the keys nothing else
    // took to the dialog, so Escape cancels from the first moment.
    let root = NodeRef::new();
    let shortcut = RenderEffect::new(move |previous: Option<Option<WindowShortcut>>| {
        drop(previous);
        root.get();
        root.window_shortcut()
    });
    on_cleanup_local(move || drop(shortcut));
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if matches!(ev.key, Key::Named(NamedKey::Escape)) {
            dialogs.escape(kind);
            ev.prevent_default();
            ev.stop_propagation();
        }
    };

    view! {
        column(
            class = "sd-os-window sd-card",
            node_ref = root,
            attr:data-kind = kind.slug(),
            a11y:role = {kind.role()},
            a11y:label = kind.title(),
            on:key_down = on_key
        ) {
            DialogBody(dialogs = dialogs, kind = kind, place = Place::Window)
        }
    }
}
