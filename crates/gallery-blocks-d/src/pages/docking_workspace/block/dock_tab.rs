use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::drag::Phase;
use super::geometry::px;
use super::panel::PanelId;
use super::targets::TAB_NARROW;
use super::tree::NodeId;
use super::workspace::Workspace;

/// How far the pointer travels before a press on a tab becomes a drag, in CSS pixels.
const DRAG_START: f32 = 5.0;

/// One tab. A press shows its panel; a drag along the strip reorders it and a drag out of the
/// strip undocks it; a double click maximises its stack. The arrow keys move along the strip,
/// Delete closes it.
#[component]
pub fn DockTab(ws: Workspace, stack: NodeId, panel: PanelId) -> impl IntoView {
    let dock = ws.dock;
    let node = NodeRef::new();
    dock.tabs.update_value(|tabs| {
        tabs.insert(panel, node);
    });
    on_cleanup_local(move || {
        dock.tabs.try_update_value(|tabs| {
            if tabs.get(&panel) == Some(&node) {
                tabs.remove(&panel);
            }
        });
    });

    // The press that may become a drag: where it started, and where along the tab it was.
    let press = StoredValue::new_local(None::<(f32, f32, f32)>);
    let place = move || dock.tab_x(stack, panel);
    let active = move || dock.placed(stack).is_some_and(|p| p.active == panel);
    let phase = move || {
        dock.drag
            .with(|d| d.filter(|d| d.panel == panel).map(|d| d.phase))
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let close_label = format!("Close {}", panel.title());

    view! {
        control(
            node_ref = node,
            class = "dockw-tab",
            tabindex = move || if active() { Focus::Sequential } else { Focus::Programmatic },
            a11y:role = {Role::Tab},
            a11y:label = panel.title(),
            a11y:selected = active,
            style:transform = move || place().map(|(x, _)| format!("translateX({x:.1}px)")),
            style:width = move || place().map(|(_, w)| px(w)),
            attr:data-active = move || on(active()),
            attr:data-focused = move || on(active() && dock.focused.get() == Some(panel)),
            attr:data-held = move || on(matches!(phase(), Some(Phase::Reorder { .. }))),
            attr:data-lifted = move || on(matches!(phase(), Some(Phase::Undocked { .. }))),
            attr:data-dirty = move || on(ws.studio.dirty_doc(panel)),
            attr:data-narrow = move || on(place().is_some_and(|(_, w)| w < TAB_NARROW)),
            on:pointer_down = move |ev| {
                if ev.button != Some(PointerButton::Primary) {
                    return;
                }
                ev.stop_propagation();
                let (x, y) = (ev.position.x.0, ev.position.y.0);
                press.set_value(Some((x, y, dock.grab_offset(stack, panel, x, y))));
                dock.activate(panel);
            },
            on:pointer_move = move |ev| {
                let Some((x0, y0, grab)) = press.get_value() else { return };
                let (x, y) = (ev.position.x.0, ev.position.y.0);
                if dock.drag.with_untracked(Option::is_none) {
                    if (x - x0).abs() + (y - y0).abs() < DRAG_START {
                        return;
                    }
                    ev.capture_pointer();
                    dock.begin_drag(panel, stack, grab, x0, y0);
                }
                dock.drag_to(x, y);
            },
            on:pointer_up = move |ev| {
                press.set_value(None);
                if dock.drag.with_untracked(Option::is_some) {
                    ev.release_pointer();
                    dock.end_drag();
                }
            },
            on:pointer_cancel = move |ev| {
                press.set_value(None);
                ev.release_pointer();
                dock.drag.set(None);
            },
            on:double_click = move |_| dock.toggle_maximize(stack),
            on:key_down = move |ev| {
                let tabs = dock.placed(stack).map(|p| p.tabs).unwrap_or_default();
                let at = tabs.iter().position(|p| *p == panel).unwrap_or(0);
                let next = match &ev.key {
                    Key::Named(NamedKey::ArrowLeft) => at.checked_sub(1),
                    Key::Named(NamedKey::ArrowRight) => (at + 1 < tabs.len()).then_some(at + 1),
                    Key::Named(NamedKey::Home) => Some(0),
                    Key::Named(NamedKey::End) => Some(tabs.len().saturating_sub(1)),
                    Key::Named(NamedKey::Delete) => {
                        dock.close(panel);
                        None
                    }
                    _ => return,
                };
                ev.prevent_default();
                ev.stop_propagation();
                if let Some(other) = next.and_then(|i| tabs.get(i).copied()) {
                    dock.activate(other);
                    if let Some(node) = dock.tabs.with_value(|t| t.get(&other).copied()) {
                        node.focus();
                    }
                }
            }
        ) {
            Lucide(icon = panel.icon(), size = IconSize::Sm, class = "dockw-tab__icon")
            text(class = "dockw-tab__title") {{panel.title()}}
            box(class = "dockw-tab__end") {
                box(class = "dockw-tab__dot")
                control(
                    class = "dockw-tab__close",
                    tabindex = Focus::Programmatic,
                    a11y:role = {Role::Button},
                    a11y:label = close_label,
                    on:pointer_down = move |ev| ev.stop_propagation(),
                    on:click = move |_| dock.close(panel)
                ) {
                    Lucide(icon = lucide::X, size = IconSize::Sm)
                }
            }
        }
    }
}
