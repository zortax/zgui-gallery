use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::chord::MODIFIERS;
use super::inspector_item::InspectorItemProps;
use super::keymap::Keymap;
use super::layout;

/// The panel beside the keyboard: the layer shown, and every keybinding of the key last
/// pointed at or pressed, the ones of this layer first. It never changes size: with no key yet
/// it shows how to pick one, in the same box.
#[component]
pub fn Inspector(keymap: Keymap) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    let layer = move || keymap.layer();
    let key = move || keymap.inspected.get();
    let rows = move || match key() {
        Some(code) => keymap.rows_with_key(code, layer()),
        None => Vec::new(),
    };
    let here = move || {
        let (layer, rows) = (layer(), rows());
        let n = rows
            .iter()
            .filter(|r| {
                r.chord
                    .is_some_and(|c| c.first.mods == layer && Some(c.first.key) == key())
            })
            .count();
        (n, rows.len())
    };
    let modifier = move || {
        key()
            .and_then(layout::cap)
            .is_some_and(|c| !c.modifier.is_empty())
    };
    let summary = move || match here() {
        _ if modifier() => "Modifier · click for its layer".to_owned(),
        (_, 0) => "Not bound".to_owned(),
        (here, all) => format!("{here} here · {all} in all"),
    };

    view! {
        column(class = "keymap-inspector", a11y:role = {Role::Region}, a11y:label = "Key details") {
            row(class = "keymap-inspector__layer") {
                text(class = "keymap-inspector__caption") {"Layer"}
                stack(class = "keymap-inspector__mods") {
                    text(class = "keymap-inspector__none", attr:data-shown = move || flag(layer().is_empty())) {"No modifier"}
                    KbdGroup(attr:data-shown = move || flag(!layer().is_empty())) {
                        {{move || {
                            let layer = layer();
                            MODIFIERS
                                .iter()
                                .filter(|(m, _)| layer.contains(*m))
                                .map(|(_, name)| view! { Kbd(class = "keymap-kbd keymap-kbd--held") {{*name}} }.into_view())
                                .collect::<Vec<_>>()
                        }}}
                    }
                }
            }
            stack(class = "keymap-inspector__body") {
                column(class = "keymap-inspector__empty", attr:data-shown = move || flag(key().is_none())) {
                    Lucide(icon = lucide::MOUSE_POINTER_2, size = IconSize::Lg)
                    text {"Point at a key to see what it runs, or focus the keyboard and press one."}
                }
                column(class = "keymap-inspector__key", attr:data-shown = move || flag(key().is_some())) {
                    row(class = "keymap-inspector__head") {
                        box(class = "keymap-inspector__cap") {{move || key().map_or("", layout::name)}}
                        column(class = "keymap-inspector__title") {
                            text(class = "keymap-inspector__name") {{move || key().map_or("", layout::name)}}
                            text(class = "keymap-inspector__count") {{summary}}
                        }
                    }
                    scroll(class = "keymap-inspector__list") {
                        for row in move || rows(), key = |row: &super::model::Row| (row.id, row.chord) {
                            InspectorItem(keymap = keymap, row = row)
                        }
                    }
                }
            }
        }
    }
}
