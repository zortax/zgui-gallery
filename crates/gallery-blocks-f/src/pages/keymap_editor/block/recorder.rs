use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::chord::{MODIFIERS, Stroke};
use super::chord_chips::StrokeChipsProps;
use super::keymap::Keymap;

/// The field that records a keybinding, in the row's keybinding cell and at its height. It
/// takes the focus when it opens; the strokes pressed show as keycaps, and while a modifier is
/// held before any stroke it shows that too.
///
/// Enter saves and Escape cancels. Every other key is recorded, and none of them reaches
/// anything else: the window's palette key, Alt with an arrow and Tab are recorded like the
/// rest. A press elsewhere cancels.
#[component]
pub fn Recorder(keymap: Keymap) -> impl IntoView {
    let node = NodeRef::new();
    let focus = RenderEffect::new(move |_| {
        if node.get().is_some() {
            node.focus();
        }
    });
    on_cleanup_local(move || drop(focus));
    let flag = |on: bool| on.then(|| "true".to_owned());
    let draft = move || keymap.draft.get();
    let waiting = move || draft().is_empty();

    view! {
        row(
            node_ref = node,
            class = "keymap-recorder",
            tabindex = Focus::Programmatic,
            a11y:role = {Role::TextInput},
            a11y:label = "New keybinding",
            a11y:value = move || draft().iter().map(|s| s.text()).collect::<Vec<_>>().join(" "),
            on:key_down = move |ev| on_key(keymap, ev),
            on:focus_out = move |_| keymap.cancel_edit(),
            on:pointer_down:stop = move |_| {},
            on:double_click:stop = move |_| {}
        ) {
            box(class = "keymap-recorder__dot") {}
            {{move || draft()
                .into_iter()
                .map(|stroke| view! { StrokeChips(stroke = stroke) }.into_view())
                .collect::<Vec<_>>()}}
            // The modifiers held before the first stroke, as faint keycaps.
            {{move || {
                let held = keymap.held.get();
                (waiting() && !held.is_empty()).then(|| {
                    let names = MODIFIERS.iter().filter(move |(m, _)| held.contains(*m));
                    view! {
                        KbdGroup(class = "keymap-recorder__held") {
                            {{names.map(|(_, name)| view! { Kbd(class = "keymap-kbd") {{*name}} }.into_view()).collect::<Vec<_>>()}}
                        }
                    }
                    .into_view()
                })
            }}}
            text(class = "keymap-recorder__hint", attr:data-shown = move || flag(waiting() && keymap.held.get().is_empty())) {
                "Press keys…"
            }
        }
    }
}

fn on_key(keymap: Keymap, ev: &mut EventCx<'_, events::KeyDown>) {
    ev.prevent_default();
    ev.stop_propagation();
    if ev.repeat {
        return;
    }
    let plain = ev.modifiers.is_empty();
    match &ev.key {
        Key::Named(NamedKey::Escape) if plain => keymap.cancel_edit(),
        Key::Named(NamedKey::Enter) if plain => {
            if !keymap.draft.with_untracked(Vec::is_empty) {
                keymap.save_edit();
            }
        }
        _ => {
            if let Some(stroke) = Stroke::from_event(ev, ev.modifiers) {
                keymap.record(stroke);
            }
        }
    }
}
