use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::apps::App;
use super::desk_icon::DeskIconViewProps;
use super::desktop::Desktop;
use super::icons::DeskIcon;
use super::marquee::MarqueeProps;

/// The bare desktop under the windows: its icons, the rubber band that selects them, and the
/// menu a right-click opens.
///
/// A press on the bare desktop captures the pointer, so the band follows it even over a
/// window or off the edge, and lets it go on release.
#[component]
pub fn DeskSurface(desktop: Desktop) -> impl IntoView {
    let icons = desktop.icons;
    let banding = StoredValue::new_local(false);
    let item = move |f: fn(Desktop)| UnsyncCallback::new(move |()| f(desktop));

    view! {
        ContextMenu {
            ContextMenuTrigger(
                class = "de-surface",
                attr:data-icons = move || Some(desktop.prefs.show_icons.get().to_string()),
                on:pointer_down = move |ev| {
                    // With the icons hidden there is nothing for a band to select.
                    if ev.button != Some(PointerButton::Primary) || !desktop.prefs.show_icons.get_untracked() {
                        return;
                    }
                    ev.capture_pointer();
                    banding.set_value(true);
                    icons.begin_band(desktop.local(ev.position), ev.modifiers.control());
                },
                on:pointer_move = move |ev| {
                    if banding.get_value() {
                        icons.stretch_band(desktop.local(ev.position));
                    }
                },
                on:pointer_up = move |ev| {
                    if banding.get_value() {
                        ev.release_pointer();
                        banding.set_value(false);
                        icons.end_band();
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    banding.set_value(false);
                    icons.end_band();
                }
            ) {
                for icon in move || icons.list.get(), key = |icon: &DeskIcon| icon.id {
                    DeskIconView(desktop = desktop, icon = icon)
                }
                Marquee(desktop = desktop)
            }
            ContextMenuContent(class = "de-desk-menu") {
                MenuItem(class = "de-desk-menu__new", on_select = item(|d| d.icons.new_folder())) {
                    Lucide(icon = lucide::FOLDER_PLUS)
                    "New Folder"
                }
                MenuItem(class = "de-desk-menu__arrange", on_select = item(|d| d.icons.arrange())) {
                    Lucide(icon = lucide::ARROW_DOWN_A_Z)
                    "Arrange Icons by Name"
                }
                MenuSeparator()
                MenuItem(class = "de-desk-menu__background", on_select = item(|d| d.prefs.next_wallpaper())) {
                    Lucide(icon = lucide::WALLPAPER)
                    "Change Background"
                }
                MenuItem(class = "de-desk-menu__settings", on_select = item(|d| d.launch(App::Settings))) {
                    Lucide(icon = lucide::SETTINGS)
                    "Display Settings"
                }
                MenuItem(class = "de-desk-menu__terminal", on_select = item(|d| d.launch(App::Terminal))) {
                    Lucide(icon = lucide::SQUARE_TERMINAL)
                    "Open in Terminal"
                }
            }
        }
    }
}
