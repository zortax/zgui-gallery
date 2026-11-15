use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::dock::Dock;
use super::drag::{Phase, Target, allowed};
use super::geometry::{Px, px};
use super::targets::{BUTTON, SPREAD, compass_button, guide, preview_at_edge, preview_on};
use super::tree::{NodeId, Zone};

/// What a drag shows over the dock: where the panel would land, the five-zone compass on the
/// stack under the pointer, and the four guides on the dock's own edges. It is one layer above
/// everything, drawn for the pointer's benefit only, so it passes every press through.
#[component]
pub fn DropOverlay(dock: Dock) -> impl IntoView {
    let undocked = move || {
        dock.drag.with(|d| match d.map(|d| (d, d.phase)) {
            Some((d, Phase::Undocked { over, target })) => Some((d, over, target)),
            _ => None,
        })
    };
    let target = move || undocked().and_then(|(_, _, t)| t);
    let preview = move || -> Option<Px> {
        let field = dock.field_px();
        match target()? {
            Target::Edge(zone) => Some(preview_at_edge(field, zone)),
            Target::Stack { stack, zone, .. } => dock
                .placed(stack)
                .map(|s| preview_on(s.place.card(field), zone)),
        }
    };
    let over = move || undocked().and_then(|(_, over, _)| over);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let guides = Zone::EDGES
        .into_iter()
        .map(|zone| view! { EdgeGuide(dock = dock, zone = zone) }.into_view())
        .collect::<Vec<_>>();
    let buttons = Zone::ALL
        .into_iter()
        .map(|zone| view! { CompassButton(dock = dock, zone = zone) }.into_view())
        .collect::<Vec<_>>();
    let rect = move |pick: fn(Px) -> f32| preview().map(|r| px(pick(r)));
    let compass_at = move |pick: fn((f32, f32)) -> f32| {
        let field = dock.field_px();
        let id: NodeId = over()?;
        let center = dock.placed(id)?.place.card(field).center();
        Some(px(pick(center) - SPREAD - BUTTON / 2.0))
    };

    view! {
        box(class = "dockw-overlay", attr:data-on = move || on(undocked().is_some()), a11y:hidden = true) {
            box(
                class = "dockw-preview",
                attr:data-on = move || on(preview().is_some()),
                style:left = move || rect(|r| r.x),
                style:top = move || rect(|r| r.y),
                style:width = move || rect(|r| r.w),
                style:height = move || rect(|r| r.h)
            ) {}
            {guides}
            box(
                class = "dockw-compass",
                attr:data-on = move || on(over().is_some()),
                style:left = move || compass_at(|c| c.0),
                style:top = move || compass_at(|c| c.1)
            ) {
                {buttons}
            }
        }
    }
}

const fn zone_icon(zone: Zone) -> &'static str {
    match zone {
        Zone::Center => lucide::SQUARE,
        Zone::Left => lucide::PANEL_LEFT,
        Zone::Right => lucide::PANEL_RIGHT,
        Zone::Top => lucide::PANEL_TOP,
        Zone::Bottom => lucide::PANEL_BOTTOM,
    }
}

/// One of the compass's five buttons, placed around the compass's middle. A zone the drop may
/// not use — the centre of a panel's own stack, the sides of a floating one — is drawn dimmed.
#[component]
fn CompassButton(dock: Dock, zone: Zone) -> impl IntoView {
    let state = move || {
        dock.drag.with(|d| {
            let d = (*d)?;
            let Phase::Undocked {
                over: Some(over),
                target,
            } = d.phase
            else {
                return None;
            };
            let placed = dock.placed(over)?;
            let hot =
                matches!(target, Some(Target::Stack { zone: z, index: None, .. }) if z == zone);
            Some(if hot {
                "hot"
            } else if allowed(&placed, &d, zone) {
                "open"
            } else {
                "off"
            })
        })
    };
    let (x, y) = compass_button((SPREAD + BUTTON / 2.0, SPREAD + BUTTON / 2.0), zone);

    view! {
        box(
            class = "dockw-zone",
            attr:data-zone = zone.key(),
            attr:data-state = move || state().map(str::to_owned),
            style:left = px(x - BUTTON / 2.0),
            style:top = px(y - BUTTON / 2.0)
        ) {
            Lucide(icon = zone_icon(zone), size = IconSize::Sm)
        }
    }
}

/// A guide on one of the dock's own edges, for a panel that should span the whole side.
#[component]
fn EdgeGuide(dock: Dock, zone: Zone) -> impl IntoView {
    let hot = move || {
        dock.drag.with(|d| matches!(d.map(|d| d.phase), Some(Phase::Undocked { target: Some(Target::Edge(z)), .. }) if z == zone))
    };
    let at = move |pick: fn((f32, f32)) -> f32| {
        Some(px(pick(guide(dock.field_px(), zone)) - BUTTON / 2.0))
    };

    view! {
        box(
            class = "dockw-zone dockw-zone--edge",
            attr:data-zone = zone.key(),
            attr:data-state = move || Some(if hot() { "hot" } else { "open" }.to_owned()),
            style:left = move || at(|c| c.0),
            style:top = move || at(|c| c.1)
        ) {
            Lucide(icon = zone_icon(zone), size = IconSize::Sm)
        }
    }
}
