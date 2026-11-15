use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::dock::Dock;
use super::drag::{Drag, Phase, Target};
use super::geometry::px;
use super::tree::Zone;

/// The undocked panel following the pointer, with a line saying what releasing it would do.
/// It floats over the dock and takes no room anywhere.
#[component]
pub fn DragGhost(dock: Dock) -> impl IntoView {
    let undocked = move || {
        dock.drag
            .get()
            .filter(|d| matches!(d.phase, Phase::Undocked { .. }))
    };
    let at = move |pick: fn(&Drag) -> f32| undocked().map(|d| px(pick(&d)));
    let panel = move || undocked().map(|d| d.panel);
    let icon = Signal::derive_local(move || panel().map_or(lucide::SQUARE, |p| p.icon()));
    let hint = move || undocked().map(|d| hint(dock, &d));
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        column(
            class = "dockw-ghost",
            a11y:hidden = true,
            attr:data-on = move || on(undocked().is_some()),
            attr:data-target = move || on(undocked().is_some_and(|d| matches!(d.phase, Phase::Undocked { target: Some(_), .. }))),
            style:left = move || at(|d| d.x + 14.0),
            style:top = move || at(|d| d.y + 12.0)
        ) {
            row(class = "dockw-ghost__tab") {
                Lucide(icon = icon, size = IconSize::Sm)
                text(class = "dockw-ghost__title") {{move || panel().map(|p| p.title())}}
            }
            text(class = "dockw-ghost__hint") {{hint}}
        }
    }
}

/// What releasing the drag here would do, in words.
fn hint(dock: Dock, drag: &Drag) -> String {
    let Phase::Undocked { target, .. } = drag.phase else {
        return String::new();
    };
    let name = |id| {
        dock.layout
            .with_untracked(|l| l.stack(id).map(|s| s.active.title()))
            .unwrap_or("the panel")
    };
    match target {
        None => "Release to cancel · Esc".to_owned(),
        Some(Target::Edge(zone)) => format!("Dock along the {} edge", zone.key()),
        Some(Target::Stack {
            stack,
            zone: Zone::Center,
            ..
        }) => format!("Add to the tabs of {}", name(stack)),
        Some(Target::Stack { stack, zone, .. }) => {
            let side = match zone {
                Zone::Left => "left of",
                Zone::Right => "right of",
                Zone::Top => "above",
                _ => "below",
            };
            format!("Split {side} {}", name(stack))
        }
    }
}
