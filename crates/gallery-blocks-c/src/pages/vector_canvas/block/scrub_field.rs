use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::inspect::Field;
use super::number_format::Format;
use super::studio::Studio;

/// A number field whose label scrubs: drag the label sideways to change the value, Shift for
/// steps of ten. The field follows the selection until it is focused; then what is typed is
/// kept until Enter or leaving it applies it, and Escape puts the value back. The arrow keys
/// step it. "Mixed" shows when the selected shapes differ, and a dash when none has it.
#[component]
pub fn ScrubField(
    studio: Studio,
    /// A letter, when there is no icon.
    #[prop(optional)]
    letter: &'static str,
    #[prop(optional)] icon: Option<&'static str>,
    /// What a reader hears it called.
    name: &'static str,
    read: fn(Studio) -> Field,
    write: fn(Studio, f64),
    format: Format,
    /// How far one pixel of scrubbing moves the value.
    #[prop(default = 1.0)]
    per_px: f64,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let value = Memo::new(move |_| read(studio));
    let off = Signal::derive_local(move || value.get() == Field::Off);
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let field = NodeRef::new();
    let show = move || draft.set(format.show(value.get_untracked()));
    let follow = RenderEffect::new(move |_| {
        let text = format.show(value.get());
        if !editing.get_untracked() {
            draft.set(text);
        }
    });
    on_cleanup_local(move || drop(follow));

    let apply = move || {
        let typed = draft.get_untracked();
        let number = typed
            .trim()
            .trim_end_matches(['°', '%'])
            .trim()
            .parse::<f64>();
        if let Ok(v) = number
            && value.get_untracked() != Field::One(format.clamp(v))
        {
            write(studio, format.clamp(v));
            studio.commit();
        }
        show();
    };
    let nudge = move |by: f64| {
        if let Some(v) = value.get_untracked().start() {
            write(studio, format.clamp(v + by));
            studio.commit();
            show();
            field.select_all();
        }
    };

    // Where a scrub started and the value then.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);

    view! {
        row(class = "vc-field", class = class, attr:data-off = move || off.get().then(|| "true".to_owned())) {
            control(
                class = "vc-field__scrub",
                attr:data-scrubbing = move || scrubbing.get().then(|| "true".to_owned()),
                a11y:hidden = true,
                on:pointer_down = move |ev| {
                    let Some(start) = value.get_untracked().start() else { return };
                    if ev.primary {
                        ev.capture_pointer();
                        grab.set_value(Some((ev.position.x.0, start)));
                        scrubbing.set(true);
                    }
                },
                on:pointer_move = move |ev| {
                    let Some((x0, start)) = grab.get_value() else { return };
                    let fast = if ev.modifiers.shift() { 10.0 } else { 1.0 };
                    let moved = f64::from(ev.position.x.0 - x0) * per_px * fast;
                    write(studio, format.clamp(start + moved));
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        grab.set_value(None);
                        scrubbing.set(false);
                        studio.commit();
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                }
            ) {
                {match icon {
                    Some(icon) => AnyView::new(view! { Lucide(icon = icon, size = IconSize::Sm) }),
                    None => AnyView::new(view! { text {{letter}} }),
                }}
            }
            Input(
                node_ref = field,
                value = draft,
                label = name,
                disabled = off,
                class = "vc-field__input",
                on:focus_in = move |_| {
                    editing.set(true);
                    field.select_all();
                },
                on:focus_out = move |_| {
                    apply();
                    editing.set(false);
                },
                on:key_down = move |ev| {
                    let by = if ev.modifiers.shift() { 10.0 } else { 1.0 };
                    match &ev.key {
                        Key::Named(NamedKey::Enter) => {
                            apply();
                            field.select_all();
                        }
                        Key::Named(NamedKey::Escape) => {
                            show();
                            field.select_all();
                        }
                        Key::Named(NamedKey::ArrowUp) => nudge(by),
                        Key::Named(NamedKey::ArrowDown) => nudge(-by),
                        _ => return,
                    }
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            )
        }
    }
}
