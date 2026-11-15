use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::apps::App;

/// A window drawn small: its title bar with three dots, and a body that hints at the
/// application, built from boxes rather than scaled down from the real window.
#[component]
pub fn MiniWindow(app: App) -> impl IntoView {
    view! {
        column(class = "de-mini", attr:data-app = app.id(), a11y:hidden = true) {
            row(class = "de-mini__bar") {
                box(class = "de-mini__dot")
                box(class = "de-mini__dot")
                box(class = "de-mini__dot")
            }
            column(class = "de-mini__body") {
                box(class = "de-mini__line")
                box(class = "de-mini__line de-mini__line--short")
                box(class = "de-mini__line")
                box(class = "de-mini__glyph") { Lucide(icon = app.icon(), size = IconSize::Lg) }
            }
        }
    }
}
