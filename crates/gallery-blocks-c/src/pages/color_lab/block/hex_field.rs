use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::lab::Lab;
use super::paint::{Format, parse_hex};

/// The colour as a hex code. A valid code applies as it is typed; Enter or leaving the field
/// records it, and Escape puts the code of the current colour back. The line underneath is
/// always there: it holds a quiet hint, and a validation message replaces it in place.
#[component]
pub fn HexField(lab: Lab) -> impl IntoView {
    let field = NodeRef::new();
    let draft = RwSignal::new_local(lab.paint.get_untracked().to_hex());
    let editing = RwSignal::new_local(false);
    let follow = RenderEffect::new(move |_| {
        let hex = lab.paint.get().to_hex();
        if !editing.get_untracked() {
            draft.set(hex);
        }
    });
    on_cleanup_local(move || drop(follow));

    let error = move || {
        if !editing.get() {
            return None;
        }
        draft.with(|text| parse_hex(text).err())
    };
    let typed = UnsyncCallback::new(move |text: String| {
        if let Ok(paint) = parse_hex(&text) {
            lab.set_paint(paint);
        }
    });
    let settle = move || {
        if parse_hex(&draft.get_untracked()).is_ok() {
            lab.commit();
        }
        draft.set(lab.paint.get_untracked().to_hex());
    };
    // The last message stays while the line fades back to the hint.
    let last = StoredValue::new_local("");
    let message = move || {
        if let Some(message) = error() {
            last.set_value(message);
        }
        last.get_value()
    };

    view! {
        column(class = "lab-hex") {
            InputGroup(
                class = "lab-hex__group",
                invalid = Signal::derive_local(move || error().is_some())
            ) {
                InputGroupInput(
                    node_ref = field,
                    value = draft,
                    on_change = typed,
                    class = "lab-hex__input",
                    a11y:label = "Hex code",
                    on:focus_in = move |_| {
                        editing.set(true);
                        field.select_all();
                    },
                    on:focus_out = move |_| {
                        settle();
                        editing.set(false);
                    },
                    on:key_down = move |ev| match &ev.key {
                        Key::Named(NamedKey::Enter) => {
                            ev.prevent_default();
                            if error().is_none() {
                                settle();
                                field.select_all();
                            }
                        }
                        Key::Named(NamedKey::Escape) => {
                            ev.stop_propagation();
                            draft.set(lab.paint.get_untracked().to_hex());
                            field.select_all();
                        }
                        _ => {}
                    }
                )
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupButton(
                        size = InputGroupButtonSize::IconXs,
                        a11y:label = "Copy hex",
                        on:click = move |_| lab.copy(lab.paint.get_untracked(), Format::Hex)
                    ) {
                        Lucide(icon = lucide::COPY, size = IconSize::Sm)
                    }
                }
            }
            // One cell holds both lines, so swapping them never changes the height.
            stack(
                class = "lab-hex__line",
                attr:data-error = move || error().map(|_| "true".to_owned()),
                a11y:live = zgui::vocab::Live::Polite
            ) {
                text(class = "lab-hex__hint") {"3, 4, 6 or 8 digits · Enter applies"}
                text(class = "lab-hex__error") {{move || message()}}
            }
        }
    }
}
