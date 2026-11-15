use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::theme::GalleryThemeProviderProps; // gallery:hide
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::arranging::settle;
use super::dock::Dock;
use super::panel::PanelId;
use super::panel_content::PanelContentProps;
use super::workspace::Workspace;

impl Dock {
    /// Whether this application can open windows at all.
    pub fn can_pop_out(self) -> bool {
        self.opener.with_value(Option::is_some)
    }

    /// Brings a popped-out panel back to the stack it came from, and closes its window.
    pub fn pop_in(self, panel: PanelId) {
        if let Some(handle) = self.returned(panel) {
            handle.close();
        }
    }

    /// Puts a popped-out panel back in the dock, handing back its window's handle.
    fn returned(self, panel: PanelId) -> Option<WindowHandle> {
        if !self.layout.with_untracked(|l| l.popped.contains(&panel)) {
            return None;
        }
        let home = self.homes.with_value(|h| h.get(&panel).copied());
        self.change(|l, mint| {
            l.popped.retain(|p| *p != panel);
            settle(l, panel, home, mint);
        });
        self.activate(panel);
        let mut handle = None;
        self.windows.update_value(|w| {
            if let Some(at) = w.iter().position(|(p, _)| *p == panel) {
                handle = Some(w.remove(at).1);
            }
        });
        handle
    }

    /// Closes every pop-out window, and brings their panels back.
    pub(super) fn close_windows(self) {
        let popped = self.layout.with_untracked(|l| l.popped.clone());
        for panel in popped {
            self.pop_in(panel);
        }
    }
}

impl Workspace {
    /// Opens `panel` in a real window of its own, the size it had in the dock.
    ///
    /// The window's view reads and writes the same signals as the dock does — signals belong to
    /// the application, not to a window — so the selection, the console and the script stay in
    /// step everywhere. Closing the window, by its own close button or by Dock back, returns the
    /// panel to the stack it came from.
    pub fn pop_out(self, panel: PanelId) {
        let dock = self.dock;
        let Some(windows) = dock.opener.get_value() else {
            return;
        };
        let field = dock.field_px();
        let card = dock.stack_of(panel).and_then(|id| {
            dock.arranged
                .with_untracked(|a| a.stack(id).map(|s| s.place.card(field)))
        });
        let (w, h) = card.map_or((520.0, 380.0), |c| {
            (c.w.clamp(380.0, 760.0), c.h.clamp(300.0, 560.0))
        });
        let near = dock.stack_of(panel);
        dock.change(|l, _| {
            l.take(panel);
            l.popped.push(panel);
        });
        dock.refocus(near);

        let theme = dock.theme; // gallery:hide
        let options = WindowOptions::new(format!("{} — harbor-run", panel.title()))
            .with_size(w, h)
            .with_min_size(320.0, 220.0)
            .on_close_request(move || {
                dock.returned(panel);
                CloseResponse::Close
            });
        let handle = windows.open(options, move || {
            let window = view! { PopOutWindow(ws = self, panel = panel) };
            // gallery:hide-start
            if let Some(state) = theme {
                return AnyView::new(view! { GalleryThemeProvider(state = state) { {window} } });
            }
            // gallery:hide-end
            AnyView::new(window)
        });
        dock.windows.update_value(|w| w.push((panel, handle)));
    }
}

/// The view of a pop-out window: the panel's name, Dock back, and the panel itself.
///
/// A new window has none of the sheets the first one installed, so its view installs the
/// block's own; the theme around it is the application's, as in every window.
#[component]
pub fn PopOutWindow(ws: Workspace, panel: PanelId) -> impl IntoView {
    install_stylesheet("block-docking-workspace", include_str!("block.css"));
    let dock = ws.dock;

    view! {
        column(class = "dockw-window") {
            row(class = "dockw-window__bar") {
                Lucide(icon = panel.icon())
                text(class = "dockw-window__title") {{panel.title()}}
                spacer()
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, on:click = move |_| dock.pop_in(panel)) {
                    Lucide(icon = lucide::PANEL_TOP_CLOSE)
                    "Dock back"
                }
            }
            box(class = "dockw-window__body") {
                PanelContent(ws = ws, panel = panel)
            }
        }
    }
}
