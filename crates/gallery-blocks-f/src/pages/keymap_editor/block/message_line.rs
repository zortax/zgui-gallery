use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::keymap::Keymap;
use super::model::Notice;

/// The line under the table, which is always there. It says how to change a keybinding, follows
/// a recording as it happens, warns of a clash with Replace and Keep both, and briefly confirms
/// what was just done. Each message has its own layer in one cell and fades in over the last,
/// and the two buttons keep their place even while hidden, so the line never changes shape.
#[component]
pub fn MessageLine(keymap: Keymap) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    let recording = move || keymap.editing.with(Option::is_some);
    let note = move || keymap.recording_note();
    let kind = move || {
        if recording() {
            if note().1 { "clash" } else { "recording" }
        } else {
            keymap.notice.with(|n| match n {
                Notice::Idle => "hint",
                Notice::Done(_) => "done",
                Notice::Conflict { .. } => "conflict",
            })
        }
    };
    let shows = move |which: &'static [&'static str]| move || flag(which.contains(&kind()));
    let conflict_text = move || {
        keymap.notice.with(|n| match n {
            Notice::Conflict { chord, others, .. } => keymap.describe_clash(*chord, others),
            _ => String::new(),
        })
    };
    let done_text = move || {
        keymap.notice.with(|n| match n {
            Notice::Done(text) => text.clone(),
            _ => String::new(),
        })
    };

    view! {
        row(class = "keymap-message", attr:data-kind = move || Some(kind().to_owned()), a11y:live = zgui::vocab::Live::Polite) {
            stack(class = "keymap-message__icon") {
                box(attr:data-shown = shows(&["hint"])) { Lucide(icon = lucide::INFO, size = IconSize::Sm) }
                box(attr:data-shown = shows(&["recording"])) { Lucide(icon = lucide::CIRCLE_DOT, size = IconSize::Sm) }
                box(attr:data-shown = shows(&["clash", "conflict"])) { Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm) }
                box(attr:data-shown = shows(&["done"])) { Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm) }
            }
            stack(class = "keymap-message__texts") {
                box(class = "keymap-message__text", attr:data-shown = shows(&["hint"])) {
                    "Double-click a row or press Enter to change its keybinding; right-click for more."
                }
                box(class = "keymap-message__text", attr:data-shown = shows(&["recording", "clash"])) {
                    {move || note().0}
                }
                box(class = "keymap-message__text", attr:data-shown = shows(&["conflict"])) {{conflict_text}}
                box(class = "keymap-message__text", attr:data-shown = shows(&["done"])) {{done_text}}
            }
            row(class = "keymap-message__actions", attr:data-shown = shows(&["conflict"])) {
                Button(
                    size = ButtonSize::Xs,
                    variant = ButtonVariant::Outline,
                    class = "keymap-message__replace",
                    on:click = move |_| keymap.replace()
                ) {"Replace"}
                Button(
                    size = ButtonSize::Xs,
                    variant = ButtonVariant::Ghost,
                    class = "keymap-message__keep",
                    on:click = move |_| keymap.keep_both()
                ) {"Keep both"}
            }
        }
    }
}
