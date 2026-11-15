//! Light, dark or the desktop's choice.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_tokens::ColorScheme;

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::theme::use_theme_state;

/// The scheme menu in the title bar.
#[component]
pub(crate) fn SchemeMenu() -> impl IntoView {
    let state = use_theme_state();
    let icon = Signal::derive_local(move || match state.scheme.get() {
        ColorScheme::Light => lucide::SUN,
        ColorScheme::Dark => lucide::MOON,
        _ => lucide::SUN_MOON,
    });
    let chosen = Binding::controlled(
        Signal::derive_local(move || state.scheme.get().name().to_owned()),
        move |name: String| {
            state.scheme.set(match name.as_str() {
                "light" => ColorScheme::Light,
                "dark" => ColorScheme::Dark,
                _ => ColorScheme::System,
            });
        },
    );

    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm, a11y:label = "Colour scheme") {
                Lucide(icon = icon)
            }
            DropdownMenuContent {
                MenuLabel {"Colour scheme"}
                MenuSeparator()
                MenuRadioGroup(value = chosen) {
                    MenuRadioItem(value = "light") {"Light"}
                    MenuRadioItem(value = "dark") {"Dark"}
                    MenuRadioItem(value = "system") {"System"}
                }
            }
        }
    }
}
