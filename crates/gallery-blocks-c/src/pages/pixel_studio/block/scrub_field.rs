use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::reactive::{Callable, RenderEffect};
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::pointer::flag;

/// A whole-number field whose label scrubs: drag the label sideways to change the value. It
/// follows the value until it is focused; then what is typed is kept until Enter or leaving
/// applies it, and Escape puts the value back. The arrow keys step it, Shift by ten.
#[component]
pub fn ScrubField(
    value: Signal<f64, LocalStorage>,
    /// Changes the value as the label is dragged; `done` records the result once.
    set: UnsyncCallback<f64>,
    done: UnsyncCallback<()>,
    /// What a reader hears it called.
    name: &'static str,
    #[prop(optional)] letter: &'static str,
    #[prop(optional)] icon: Option<&'static str>,
    #[prop(optional)] unit: &'static str,
    min: f64,
    max: f64,
    /// How many pixels of dragging move the value by one.
    #[prop(default = 4.0)]
    px_per_step: f64,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let show = move |v: f64| format!("{v:.0}{unit}");
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let field = NodeRef::new();
    let follow = RenderEffect::new(move |_| {
        let text = show(value.get());
        if !editing.get_untracked() {
            draft.set(text);
        }
    });
    on_cleanup_local(move || drop(follow));

    let clamp = move |v: f64| v.round().clamp(min, max);
    let commit = move |v: f64| {
        if clamp(v) != value.get_untracked() {
            set.run(clamp(v));
            done.run(());
        }
        draft.set(show(value.get_untracked()));
    };
    let apply = move || {
        let typed = draft.get_untracked();
        match typed.trim().trim_end_matches(unit).trim().parse::<f64>() {
            Ok(v) => commit(v),
            Err(_) => draft.set(show(value.get_untracked())),
        }
    };

    // Where a scrub started and the value then.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);

    view! {
        row(class = "ps-field", class = class) {
            control(
                class = "ps-field__scrub",
                attr:data-scrubbing = move || flag(scrubbing.get()),
                a11y:hidden = true,
                on:pointer_down = move |ev| {
                    if ev.primary {
                        ev.capture_pointer();
                        grab.set_value(Some((ev.position.x.0, value.get_untracked())));
                        scrubbing.set(true);
                    }
                },
                on:pointer_move = move |ev| {
                    let Some((x0, start)) = grab.get_value() else { return };
                    let moved = f64::from(ev.position.x.0 - x0) / px_per_step;
                    let next = clamp(start + moved);
                    if next != value.get_untracked() {
                        set.run(next);
                    }
                },
                on:pointer_up = move |ev| {
                    if let Some((_, start)) = grab.get_value() {
                        ev.release_pointer();
                        grab.set_value(None);
                        scrubbing.set(false);
                        if value.get_untracked() != start {
                            done.run(());
                        }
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
                class = "ps-field__input",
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
                        Key::Named(NamedKey::Enter) => apply(),
                        Key::Named(NamedKey::Escape) => draft.set(show(value.get_untracked())),
                        Key::Named(NamedKey::ArrowUp) => commit(value.get_untracked() + by),
                        Key::Named(NamedKey::ArrowDown) => commit(value.get_untracked() - by),
                        _ => return,
                    }
                    field.select_all();
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            )
        }
    }
}
