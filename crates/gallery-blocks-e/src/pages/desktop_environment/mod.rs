//! The Desktop Environment block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::desktop_environment::DesktopEnvironmentProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/desktop_environment.rs",
    "block/desktop.rs",
    "block/launching.rs",
    "block/placement.rs",
    "block/modes.rs",
    "block/window.rs",
    "block/icons.rs",
    "block/switcher.rs",
    "block/prefs.rs",
    "block/keys.rs",
    "block/geometry.rs",
    "block/dock_layout.rs",
    "block/apps.rs",
    "block/wallpaper.rs",
    "block/picture.rs",
    "block/top_panel.rs",
    "block/activities_button.rs",
    "block/app_name.rs",
    "block/panel_clock.rs",
    "block/system_menu.rs",
    "block/desk.rs",
    "block/desk_surface.rs",
    "block/desk_icon.rs",
    "block/folder_glyph.rs",
    "block/marquee.rs",
    "block/window_frame.rs",
    "block/open_window.rs",
    "block/title_bar.rs",
    "block/window_buttons.rs",
    "block/resize_handles.rs",
    "block/snap_preview.rs",
    "block/app_view.rs",
    "block/terminal_app.rs",
    "block/shell_program.rs",
    "block/shell_output.rs",
    "block/notes_app.rs",
    "block/files_app.rs",
    "block/files_sidebar.rs",
    "block/file_tile.rs",
    "block/places.rs",
    "block/calculator_app.rs",
    "block/calc.rs",
    "block/settings_app.rs",
    "block/appearance_page.rs",
    "block/wallpaper_choice.rs",
    "block/accent_swatch.rs",
    "block/dock_page.rs",
    "block/setting_row.rs",
    "block/about_app.rs",
    "block/dock.rs",
    "block/dock_item.rs",
    "block/overview_backdrop.rs",
    "block/backdrop.rs",
    "block/overview_label.rs",
    "block/workspace_strip.rs",
    "block/workspace_row.rs",
    "block/workspace_thumb.rs",
    "block/mini_window.rs",
    "block/switcher_overlay.rs",
    "block/switcher_panel.rs",
    "block/switcher_card.rs",
    "block/lock_screen.rs",
    "block/lock_surface.rs",
    "block/format.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Super"],
        action: "Open or close the overview",
    },
    KeyDoc {
        keys: &["Alt+Tab", "Alt+Shift+Tab"],
        action: "Switch windows; releasing Alt brings the chosen one forward",
    },
    KeyDoc {
        keys: &["Ctrl+Alt+←", "Ctrl+Alt+→"],
        action: "Tile the focused window to the left or right half",
    },
    KeyDoc {
        keys: &["Ctrl+Alt+↑", "Ctrl+Alt+↓"],
        action: "Maximize the focused window, or put it back",
    },
    KeyDoc {
        keys: &["Alt+F4"],
        action: "Close the focused window",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Close the switcher or the overview",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Desktop Environment",
            lead = "A small desktop with a panel, a magnifying dock and windows you can drag, \
                    resize, tile, minimize and arrange in an overview. The terminal runs \
                    zgui-terminal.",
            trail = vec!["Blocks", "Desktop"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                DesktopEnvironment()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "calendar") {"Calendar"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "textarea") {"Textarea"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "avatar") {"Avatar"}
                    PageLink(to = "ecosystem/terminal") {"Terminal"}
                }
                Prose(text = "Minimizing, the overview and workspace switches are all one \
                    transitioned `transform` computed from the window's box. `Presence` keeps \
                    closing windows mounted until their exit animation ends.")
            }
        }
    }
}
