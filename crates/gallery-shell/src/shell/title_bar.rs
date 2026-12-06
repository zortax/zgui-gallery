//! The strip across the top: navigation, search, theme and the window buttons.
//!
//! The strip is also the handle the window is moved by. A press on a control stops before it
//! reaches the strip, so only presses on empty space start a move.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::nav::use_nav;

use super::palette::use_palette;
use super::scheme_menu::SchemeMenuProps;
use super::theme_picker::ThemePickerProps;
use super::window_controls::WindowControlsProps;

/// The sidebar's open state, shared between the title bar's toggle and the sidebar provider.
#[derive(Copy, Clone)]
pub(crate) struct SidebarOpen(pub(crate) RwSignal<bool, zgui::reactive::LocalStorage>);

/// The title bar.
#[component]
pub(crate) fn TitleBar() -> impl IntoView {
    let window = use_window();
    let nav = use_nav();
    let palette = use_palette();
    let sidebar = use_local_context::<SidebarOpen>().expect("the shell provides the sidebar state");
    let window_controls = window.capabilities().window_controls;

    view! {
        row(class = "titlebar", on:pointer_down = window.move_drag_handler()) {
            row(class = "titlebar__group", on:pointer_down = window.no_drag_handler()) {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Toggle navigation",
                    on:click = move |_| sidebar.0.update(|open| *open = !*open)
                ) {
                    Lucide(icon = lucide::PANEL_LEFT)
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Back",
                    disabled = Signal::derive_local(move || !nav.can_go_back()),
                    on:click = move |_| nav.go_back()
                ) {
                    Lucide(icon = lucide::ARROW_LEFT)
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Forward",
                    disabled = Signal::derive_local(move || !nav.can_go_forward()),
                    on:click = move |_| nav.go_forward()
                ) {
                    Lucide(icon = lucide::ARROW_RIGHT)
                }
            }
            row(class = "titlebar__brand") {
                box(class = "brand-mark") { text(class = "brand-mark__glyph") {"z"} }
                text(class = "brand-name") {"zgui"}
                text(class = "brand-sub") {"gallery"}
            }
            box(class = "titlebar__fill") {}
            control(
                class = "titlebar__search",
                tabindex = Focus::Sequential,
                a11y:label = "Search the gallery",
                on:pointer_down = window.no_drag_handler(),
                on:click = move |_| palette.open.set(true)
            ) {
                Lucide(icon = lucide::SEARCH, size = zgui_ui_icons::IconSize::Sm)
                text(class = "titlebar__search-text") {"Search components, blocks, themes…"}
                KbdGroup { Kbd {"Ctrl"} Kbd {"K"} }
            }
            box(class = "titlebar__fill") {}
            row(class = "titlebar__group", on:pointer_down = window.no_drag_handler()) {
                ThemePicker()
                SchemeMenu()
                // A page of a browser is no window: there is nothing to minimise or close.
                if move || window_controls {
                    Separator(orientation = SeparatorOrientation::Vertical, class = "titlebar__divider")
                    WindowControls()
                }
            }
        }
    }
}
