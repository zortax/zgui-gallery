use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::channel::Channel;
use super::lab::Lab;

/// A channel's value as a field. It follows the colour until it is focused; then what is
/// typed is kept until Enter or leaving the field applies it, and Escape puts the value back.
/// The up and down arrows step it.
#[component]
pub fn NumberField(lab: Lab, channel: Channel) -> impl IntoView {
    let field = NodeRef::new();
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let show = move || draft.set(channel.format(lab.channel(channel)));
    let follow = RenderEffect::new(move |_| {
        let value = channel.format(lab.channel(channel));
        if !editing.get_untracked() {
            draft.set(value);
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
        if let Ok(value) = number {
            lab.set_channel(channel, value);
            lab.commit();
        }
        show();
    };
    let nudge = move |by: f64| {
        lab.set_channel(channel, lab.channel(channel) + by * channel.step());
        lab.commit();
        show();
        field.select_all();
    };

    view! {
        Input(
            node_ref = field,
            value = draft,
            label = channel.name(),
            class = "lab-number",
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
