//! The window-wide keys.

use std::cell::RefCell;
use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use gallery_kit::nav::use_nav;
use gallery_kit::theme::use_theme_state;

use super::palette::use_palette;

/// Listens on the window root for the gallery's keys:
///
/// | Keys | Action |
/// |---|---|
/// | Ctrl+K | open the command palette |
/// | Alt+Left, Alt+Right | back and forward |
/// | Ctrl+Shift+L | next colour scheme |
/// | Ctrl+Shift+T, Ctrl+Shift+R | next and previous theme |
#[component]
pub(crate) fn Shortcuts() -> impl IntoView {
    let anchor = NodeRef::new();
    let nav = use_nav();
    let palette = use_palette();
    let theme = use_theme_state();
    let held: Rc<RefCell<Vec<ListenerGuard>>> = Rc::new(RefCell::new(Vec::new()));
    let watching = {
        let held = Rc::clone(&held);
        RenderEffect::new(move |_| {
            if anchor.get().is_none() || !held.borrow().is_empty() {
                return;
            }
            let Some(root) = anchor.window_root() else {
                return;
            };
            let chords = root.listen(
                events::KEY_DOWN,
                zgui::vocab::ListenerOptions::CAPTURE,
                move |ev: &mut EventCx<'_, events::KeyDown>| {
                    let letter = |wanted: &str| matches!(&ev.key, Key::Character(text) if text.eq_ignore_ascii_case(wanted));
                    let primary = ev.modifiers.primary();
                    let shift = ev.modifiers.shift();
                    let handled = if primary && shift && letter("l") {
                        theme.cycle_scheme();
                        true
                    } else if primary && shift && letter("t") {
                        theme.cycle(1);
                        true
                    } else if primary && shift && letter("r") {
                        theme.cycle(-1);
                        true
                    } else {
                        false
                    };
                    if handled {
                        ev.prevent_default();
                        ev.stop_propagation();
                    }
                },
            );
            // The palette and history keys listen on the way up, so a page that uses Ctrl+K or
            // Alt+arrows itself (a launcher, an editor, a board) receives them first and can stop
            // them.
            let history = root.listen(
                events::KEY_DOWN,
                zgui::vocab::ListenerOptions::default(),
                move |ev: &mut EventCx<'_, events::KeyDown>| {
                    let palette_key = ev.modifiers.primary()
                        && !ev.modifiers.shift()
                        && matches!(&ev.key, Key::Character(text) if text.eq_ignore_ascii_case("k"));
                    if palette_key {
                        palette.open.update(|open| *open = !*open);
                        ev.prevent_default();
                        ev.stop_propagation();
                        return;
                    }
                    if !ev.modifiers.alt() || focus_is_text_entry() {
                        return;
                    }
                    let handled = match ev.key {
                        Key::Named(NamedKey::ArrowLeft) => {
                            nav.go_back();
                            true
                        }
                        Key::Named(NamedKey::ArrowRight) => {
                            nav.go_forward();
                            true
                        }
                        _ => false,
                    };
                    if handled {
                        ev.prevent_default();
                        ev.stop_propagation();
                    }
                },
            );
            let mut held = held.borrow_mut();
            held.extend(chords);
            held.extend(history);
        })
    };
    on_cleanup_local(move || drop(watching));

    view! { box(node_ref = anchor, class = "gallery-shortcuts") {} }
}
