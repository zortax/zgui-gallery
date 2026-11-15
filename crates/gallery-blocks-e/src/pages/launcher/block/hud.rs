use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::state::{Hud, Runner};

/// What the desktop shows once the window has closed on an action.
///
/// Each HUD is keyed by its id, so a new one is a new element and its keyframes play from the
/// start: the pill rises and fades away by itself, and for something that opens, its icon
/// zooms up out of where the window was. Both float over the desktop and let presses through.
#[component]
pub fn HudLayer(runner: Runner) -> impl IntoView {
    view! {
        box(class = "launcher-huds", a11y:live = zgui::vocab::Live::Polite) {
            for hud in move || runner.hud.get().into_iter().collect::<Vec<_>>(), key = |h: &Hud| h.id {
                HudView(hud = hud)
            }
        }
    }
}

#[component]
fn HudView(hud: Hud) -> impl IntoView {
    let Hud {
        text,
        icon,
        tint,
        glyph,
        ..
    } = hud;
    let zoom = tint.map(|tint| {
        view! {
            box(class = "launcher-zoom", style:background-color = move || Some(tint.to_owned()), a11y:hidden = true) {
                Lucide(icon = icon, size = IconSize::Lg)
            }
        }
        .into_view()
    });
    let mark = match glyph {
        Some(glyph) => AnyView::new(view! { text(class = "launcher-hud__glyph") {{glyph}} }),
        None => AnyView::new(view! { Lucide(icon = icon, size = IconSize::Sm) }),
    };

    view! {
        {zoom}
        row(class = "launcher-hud") {
            {mark}
            text {{text}}
        }
    }
}
