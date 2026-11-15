//! The parts of a stack a pointer can aim at while dragging: the tabs along its strip, the five
//! buttons of its compass, the guides on the dock's edges, and the rectangle a drop would fill.

use super::geometry::{INSET, Px, STRIP};
use super::panel::PanelId;
use super::tree::Zone;

/// The room the strip keeps on its right for the maximise button and the menu.
pub const ACTIONS: f32 = 58.0;
const TAB_ICON: f32 = 32.0;
const TAB_MAX: f32 = 260.0;
/// What a tab needs besides its title: its padding, its icon and its close button.
const TAB_CHROME: f32 = 60.0;
/// The size of one compass button, and how far the outer four sit from the middle one.
pub const BUTTON: f32 = 34.0;
pub const SPREAD: f32 = 40.0;
/// How far the dock-edge guides sit inside the dock.
const GUIDE_MARGIN: f32 = 12.0;
/// The share of the dock a panel dropped on one of its edges takes.
pub const EDGE_SHARE: f32 = 0.26;

/// How wide each panel's title is in the theme's font, in CSS pixels, by `PanelId`.
pub type TitleWidths = [f32; PanelId::ALL.len()];

/// How wide a tab would like to be: its title, as wide as the theme sets it, and the rest of it.
/// The strip is laid out by arithmetic from these; a tab narrower than it would like ellipsizes.
fn natural(titles: &TitleWidths, panel: PanelId) -> f32 {
    (TAB_CHROME + titles[panel as usize]).min(TAB_MAX)
}

/// How wide each tab of a strip on a card `card_w` pixels wide is. They are as wide as they
/// would like when they all fit; otherwise the showing tab keeps its width as far as it can and
/// the others share the rest, down to just their icon.
pub fn tab_widths(
    card_w: f32,
    tabs: &[PanelId],
    active: PanelId,
    titles: &TitleWidths,
) -> Vec<f32> {
    let room = (card_w - ACTIONS - 8.0).max(TAB_ICON);
    let wanted: Vec<f32> = tabs.iter().map(|p| natural(titles, *p)).collect();
    if wanted.iter().sum::<f32>() <= room {
        return wanted;
    }
    let others = tabs.len().saturating_sub(1) as f32;
    let mine = natural(titles, active)
        .min(room - others * TAB_ICON)
        .max(TAB_ICON);
    let rest: f32 = tabs
        .iter()
        .zip(&wanted)
        .filter(|(p, _)| **p != active)
        .map(|(_, w)| w)
        .sum();
    let share = ((room - mine) / rest.max(1.0)).min(1.0);
    tabs.iter()
        .zip(wanted)
        .map(|(p, w)| {
            if *p == active {
                mine
            } else {
                (w * share).max(TAB_ICON)
            }
        })
        .collect()
}

/// Narrower than this, a tab shows only its icon.
pub const TAB_NARROW: f32 = 72.0;

/// Where along `order` a tab whose middle is `middle` pixels into the strip would go.
pub fn slot_at(order: &[(PanelId, f32)], middle: f32) -> usize {
    let mut start = 0.0;
    let mut index = 0;
    for (_, width) in order {
        if middle > start + width / 2.0 {
            index += 1;
        }
        start += width;
    }
    index
}

/// The tab strip of a card.
pub fn strip(card: Px) -> Px {
    Px {
        x: card.x + 1.0,
        y: card.y + 1.0,
        w: card.w - 2.0,
        h: STRIP,
    }
}

/// Where the first tab of a card starts.
pub fn tabs_left(card: Px) -> f32 {
    card.x + 5.0
}

/// The middle of the compass button for `zone`, around a compass centred on `center`.
pub fn compass_button(center: (f32, f32), zone: Zone) -> (f32, f32) {
    let (x, y) = center;
    match zone {
        Zone::Center => (x, y),
        Zone::Left => (x - SPREAD, y),
        Zone::Right => (x + SPREAD, y),
        Zone::Top => (x, y - SPREAD),
        Zone::Bottom => (x, y + SPREAD),
    }
}

/// The middle of the guide on the dock's own edge `zone`.
pub fn guide(field: (f32, f32), zone: Zone) -> (f32, f32) {
    let (w, h) = field;
    let near = GUIDE_MARGIN + BUTTON / 2.0;
    match zone {
        Zone::Left => (near, h / 2.0),
        Zone::Right => (w - near, h / 2.0),
        Zone::Top => (w / 2.0, near),
        Zone::Bottom => (w / 2.0, h - near),
        Zone::Center => (w / 2.0, h / 2.0),
    }
}

/// Whether a point is on the button centred on `center`.
pub fn on_button(center: (f32, f32), x: f32, y: f32) -> bool {
    (x - center.0).abs() <= BUTTON / 2.0 && (y - center.1).abs() <= BUTTON / 2.0
}

/// Where a panel dropped on `zone` of the card `card` would be.
pub fn preview_on(card: Px, zone: Zone) -> Px {
    card.part(zone)
}

/// Where a panel dropped on the dock's edge `zone` would be.
pub fn preview_at_edge(field: (f32, f32), zone: Zone) -> Px {
    let (w, h) = field;
    let whole = Px {
        x: 0.0,
        y: 0.0,
        w,
        h,
    }
    .inset(INSET);
    match zone {
        Zone::Left => Px {
            w: whole.w * EDGE_SHARE,
            ..whole
        },
        Zone::Right => Px {
            x: whole.x + whole.w * (1.0 - EDGE_SHARE),
            w: whole.w * EDGE_SHARE,
            ..whole
        },
        Zone::Top => Px {
            h: whole.h * EDGE_SHARE,
            ..whole
        },
        Zone::Bottom => Px {
            y: whole.y + whole.h * (1.0 - EDGE_SHARE),
            h: whole.h * EDGE_SHARE,
            ..whole
        },
        Zone::Center => whole,
    }
}
