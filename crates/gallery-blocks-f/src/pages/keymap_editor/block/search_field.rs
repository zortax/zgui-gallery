use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::chord::Stroke;
use super::chord_chips::StrokeChipsProps;
use super::keymap::{Keymap, SearchMode};

/// Search by name, or, with the keyboard toggle on, by keystroke.
///
/// One field has the focus in both modes; what changes is what its keys mean. Searching by
/// keystroke, every key pressed in it is searched for (the window's own shortcuts included) and
/// nothing is typed, except Escape, which goes back to searching by name, Backspace, which clears
/// the keystrokes, and Tab, which moves on. The keystrokes are drawn as keycaps over the field,
/// which fades out underneath, so turning the mode on moves nothing. Alt+K turns it on.
#[component]
pub fn SearchField(keymap: Keymap) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    let by_keys = move || keymap.search_mode.get() == SearchMode::Keys;
    let set_mode = move |on: bool| {
        keymap.set_search_mode(if on {
            SearchMode::Keys
        } else {
            SearchMode::Text
        });
        keymap.search_field.focus();
    };
    let recording = Binding::controlled(Signal::derive_local(by_keys), set_mode);
    let keys = move || keymap.search_keys.get();

    view! {
        InputGroup(class = "keymap-search", attr:data-keys = move || flag(by_keys())) {
            InputGroupAddon {
                Lucide(icon = lucide::SEARCH, size = IconSize::Sm)
            }
            box(class = "keymap-search__slot") {
                InputGroupInput(
                    node_ref = keymap.search_field,
                    value = keymap.query,
                    placeholder = "Search commands",
                    class = "keymap-search__input",
                    a11y:description = move || {
                        if by_keys() {
                            "Press the keystroke to search for"
                        } else {
                            "Matches names, identifiers and contexts"
                        }
                        .to_owned()
                    },
                    on:key_down = move |ev| {
                        let alt_k = ev.modifiers == Modifiers::ALT
                            && matches!(&ev.key, Key::Character(t) if t.eq_ignore_ascii_case("k"));
                        if !by_keys() {
                            if alt_k {
                                ev.prevent_default();
                                ev.stop_propagation();
                                set_mode(true);
                            }
                            return;
                        }
                        let plain = ev.modifiers.is_empty();
                        match &ev.key {
                            Key::Named(NamedKey::Tab) if plain || ev.modifiers == Modifiers::SHIFT => return,
                            Key::Named(NamedKey::Escape) if plain => set_mode(false),
                            Key::Named(NamedKey::Backspace) if plain => keymap.search_keys.set(Vec::new()),
                            _ if !ev.repeat => {
                                if let Some(stroke) = Stroke::from_event(ev, ev.modifiers) {
                                    keymap.search_record(stroke);
                                }
                            }
                            _ => {}
                        }
                        // Taken: nothing is typed into the field, and nothing else acts on it.
                        ev.prevent_default();
                        ev.stop_propagation();
                    }
                )
                // The keystrokes searched for, drawn over the field. It is a picture of what
                // the field holds, so presses pass through it to the field.
                row(class = "keymap-keybox", attr:data-shown = move || flag(by_keys())) {
                    box(class = "keymap-keybox__placeholder", attr:data-shown = move || flag(keys().is_empty())) {
                        "Press a keystroke…"
                    }
                    {{move || keys()
                        .into_iter()
                        .map(|stroke| view! { StrokeChips(stroke = stroke) }.into_view())
                        .collect::<Vec<_>>()}}
                }
            }
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                Tooltip {
                    TooltipTrigger {
                        Toggle(
                            pressed = recording,
                            size = ToggleSize::Sm,
                            label = "Search by keystroke",
                            class = "keymap-search__record"
                        ) {
                            Lucide(icon = lucide::KEYBOARD, size = IconSize::Sm)
                        }
                    }
                    TooltipContent { "Search by keystroke " KbdGroup { Kbd {"Alt"} Kbd {"K"} } }
                }
            }
        }
    }
}
