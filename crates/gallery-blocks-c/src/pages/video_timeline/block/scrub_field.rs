use zgui::prelude::*;
use zgui::reactive::{Callable, RenderEffect};
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::pointer::flag;

/// How a field shows and limits its number.
#[derive(Copy, Clone, Debug)]
pub struct Format {
    pub decimals: usize,
    pub unit: &'static str,
    pub min: f64,
    pub max: f64,
    /// How far one pixel of scrubbing moves the value.
    pub per_px: f64,
}

impl Format {
    fn show(self, value: Option<f64>) -> String {
        value.map_or_else(|| "–".to_owned(), |v| format!("{v:.*}", self.decimals))
    }

    fn clamp(self, value: f64) -> f64 {
        let scale = 10_f64.powi(self.decimals as i32);
        ((value * scale).round() / scale).clamp(self.min, self.max)
    }
}

/// A number field whose label scrubs: drag the label sideways to change the value, Shift for
/// ten times as fast. The field follows the clip until it is focused; then what is typed is
/// kept until Enter or leaving applies it, and Escape puts the value back. The arrow keys step
/// it. With no value, for a clip it does not apply to, it shows a dash and is disabled.
#[component]
pub fn ScrubField(
    value: Signal<Option<f64>, LocalStorage>,
    /// Changes the value as the label is dragged; `done` records the result once.
    set: UnsyncCallback<f64>,
    done: UnsyncCallback<()>,
    /// What a reader hears it called.
    name: &'static str,
    letter: &'static str,
    format: Format,
) -> impl IntoView {
    let off = Signal::derive_local(move || value.get().is_none());
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let field = NodeRef::new();
    let follow = RenderEffect::new(move |_| {
        let text = format.show(value.get());
        if !editing.get_untracked() {
            draft.set(text);
        }
    });
    on_cleanup_local(move || drop(follow));

    let show = move || draft.set(format.show(value.get_untracked()));
    let commit = move |v: f64| {
        if value.get_untracked() != Some(format.clamp(v)) {
            set.run(format.clamp(v));
            done.run(());
        }
        show();
    };
    let apply = move || {
        let typed = draft.get_untracked();
        match typed
            .trim()
            .trim_end_matches(format.unit)
            .trim()
            .parse::<f64>()
        {
            Ok(v) => commit(v),
            Err(_) => show(),
        }
    };

    // Where a scrub started and the value then.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);

    view! {
        row(class = "vt-field", attr:data-off = move || flag(off.get())) {
            control(
                class = "vt-field__scrub",
                attr:data-scrubbing = move || flag(scrubbing.get()),
                a11y:hidden = true,
                on:pointer_down = move |ev| {
                    let Some(start) = value.get_untracked() else { return };
                    if ev.button == Some(PointerButton::Primary) {
                        ev.capture_pointer();
                        grab.set_value(Some((ev.position.x.0, start)));
                        scrubbing.set(true);
                    }
                },
                on:pointer_move = move |ev| {
                    let Some((x0, start)) = grab.get_value() else { return };
                    let fast = if ev.modifiers.shift() { 10.0 } else { 1.0 };
                    let moved = f64::from(ev.position.x.0 - x0) * format.per_px * fast;
                    let next = format.clamp(start + moved);
                    if value.get_untracked() != Some(next) {
                        set.run(next);
                    }
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        grab.set_value(None);
                        scrubbing.set(false);
                        done.run(());
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                    done.run(());
                }
            ) {
                text {{letter}}
            }
            Input(
                node_ref = field,
                value = draft,
                label = name,
                disabled = off,
                class = "vt-field__input",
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
                    let now = value.get_untracked();
                    match &ev.key {
                        Key::Named(NamedKey::Enter) => apply(),
                        Key::Named(NamedKey::Escape) => show(),
                        Key::Named(NamedKey::ArrowUp) => commit(now.unwrap_or_default() + by),
                        Key::Named(NamedKey::ArrowDown) => commit(now.unwrap_or_default() - by),
                        _ => return,
                    }
                    field.select_all();
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            )
            text(class = "vt-field__unit") {{format.unit}}
        }
    }
}
