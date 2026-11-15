//! A small panel of real components, rendered inside a nested provider in one theme's tokens.

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::prelude::IconSize;
use gallery_kit::theme::{GalleryTheme, use_theme_state};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;

use crate::pages::theme_facts::Facts;

/// One scheme of `theme`, drawn with a handful of components.
#[component]
pub(super) fn MiniPreview(theme: &'static GalleryTheme, dark: bool) -> impl IntoView {
    let state = use_theme_state();
    let light = Signal::stored_local(Theme::light().with_css(theme.light_css()));
    let dark_set = Signal::stored_local(Theme::dark().with_css(theme.dark_css()));
    let scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    let caption = if dark { "Dark" } else { "Light" };
    let heading = format!("\"{}\", sans-serif", Facts::of(theme).heading);
    let use_it = move |_: &mut EventCx<'_, events::Click>| {
        state.theme.set(theme);
        state.scheme.set(scheme);
    };

    view! {
        column(class = "theme-mini-frame") {
            row(class = "theme-mini-frame__caption") {
                text(class = "theme-mini-frame__scheme") {{caption}}
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Xs, on:click = use_it) {
                    text {"Use"}
                    Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
                }
            }
            ThemeProvider(light = light, dark = dark_set, scheme = scheme) {
                column(class = "theme-mini gallery-isolate") {
                    row(class = "theme-mini__bar") {
                        column(class = "theme-mini__heading") {
                            text(class = "theme-mini__title", style:font-family = Some(heading)) {"Deployments"}
                            text(class = "theme-mini__hint") {"3 services · 2m ago"}
                        }
                        Badge(variant = BadgeVariant::Success) {"Live"}
                    }
                    Input(placeholder = "Search services", label = "Search services")
                    row(class = "theme-mini__controls") {
                        Switch(default_checked = true)
                        Checkbox(default_checked = Checked::Yes)
                        Badge(variant = BadgeVariant::Secondary) {"v2.4"}
                        Badge(variant = BadgeVariant::Warning) {"1 pending"}
                    }
                    Progress(value = Some(62.0), label = "Rollout")
                    row(class = "theme-mini__actions") {
                        Button(size = ButtonSize::Sm) {"Deploy"}
                        Button(size = ButtonSize::Sm, variant = ButtonVariant::Outline) {"Logs"}
                    }
                }
            }
        }
    }
}
