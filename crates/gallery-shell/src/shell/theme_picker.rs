//! The theme picker in the title bar: every theme as a miniature window.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_tokens::ColorScheme;

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::nav::use_nav;
use gallery_kit::theme::{THEMES, ThemePreviewProps, use_theme_state};

/// A popover with a card per theme. Pressing a card switches the window to that theme.
#[component]
pub(crate) fn ThemePicker() -> impl IntoView {
    let state = use_theme_state();
    let nav = use_nav();
    let open = RwSignal::new_local(false);

    view! {
        Popover(open = open) {
            PopoverTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "titlebar__theme") {
                Lucide(icon = lucide::PALETTE)
                text {{move || state.theme.get().name}}
            }
            PopoverContent(class = "theme-picker") {
                PopoverHeader(class = "theme-picker__head") {
                    PopoverTitle {"Theme"}
                    PopoverDescription {{move || state.theme.get().description}}
                }
                ThemeCards()
                row(class = "theme-picker__foot") {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = move |_| {
                            open.set(false);
                            nav.navigate("tools/themes");
                        }
                    ) {
                        Lucide(icon = lucide::LAYOUT_GRID)
                        "All themes"
                    }
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = move |_| {
                            open.set(false);
                            nav.navigate("tools/theme-builder");
                        }
                    ) {
                        Lucide(icon = lucide::PAINTBRUSH)
                        "Theme builder"
                    }
                }
            }
        }
    }
}

/// One card per theme, rebuilt each time the picker opens.
#[component]
fn ThemeCards() -> impl IntoView {
    let state = use_theme_state();
    let dark = Signal::derive_local(move || state.scheme.get() != ColorScheme::Light);
    let cards = THEMES
        .iter()
        .map(|theme| {
            let chosen = move || (state.theme.get().id == theme.id).then(|| "true".to_owned());
            view! {
                control(
                    class = "theme-card",
                    attr:data-chosen = chosen,
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::Button},
                    a11y:label = theme.name,
                    on:click = move |_| state.theme.set(theme)
                ) {
                    ThemePreview(theme = theme, dark = dark)
                    text(class = "theme-card__name") {{theme.name}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! { box(class = "theme-picker__grid") {{cards}} }
}
