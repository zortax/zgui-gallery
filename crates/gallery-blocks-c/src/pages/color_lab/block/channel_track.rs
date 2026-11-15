use zgui::prelude::*;
use zgui::{component, view};

use super::channel::{Channel, gradient};
use super::checkerboard::CheckerboardProps;
use super::color::{MAX_CHROMA, Oklch};
use super::lab::Lab;
use super::pointer::{arrow_step, fraction};

/// A slider for one channel, whose track shows the colours the channel reaches from the
/// colour being edited. The hue and opacity strips under the plane are the same control,
/// drawn taller.
#[component]
pub fn ChannelTrack(
    lab: Lab,
    channel: Channel,
    /// The strips under the plane are drawn taller than the inspector's rows.
    #[prop(default = false)]
    strip: bool,
) -> impl IntoView {
    let node = NodeRef::new();
    let dragging = RwSignal::new_local(false);
    let max = channel.max();
    let set_from = move |x: f32| {
        if let Some((t, _)) = fraction(node, (x, 0.0)) {
            lab.set_channel(channel, t * max);
        }
    };
    let position = move || Some(format!("{:.3}%", lab.channel(channel) / max * 100.0));
    let fill = move || Some(gradient(&channel.stops(lab.paint.get(), lab.ok())));
    // Chroma beyond this mark leaves sRGB for this lightness and hue.
    let limit = move || {
        let ok = lab.ok();
        let room = Oklch { c: 0.0, ..ok }.max_chroma();
        Some(format!("{:.3}%", room / MAX_CHROMA * 100.0))
    };
    let checker = (channel == Channel::Alpha).then(|| view! { Checkerboard() }.into_view());
    let gamut = (channel == Channel::Chroma).then(|| {
        view! { box(class = "lab-track__limit", style:left = limit, a11y:hidden = true) }
            .into_view()
    });

    view! {
        control(
            node_ref = node,
            class = "lab-track",
            tabindex = Focus::Sequential,
            attr:data-size = if strip { "strip" } else { "row" },
            attr:data-dragging = move || dragging.get().then(|| "true".to_owned()),
            a11y:role = {Role::Slider},
            a11y:label = channel.name(),
            a11y:numeric_value = move || lab.channel(channel),
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.capture_pointer();
                dragging.set(true);
                set_from(ev.position.x.0);
                node.focus();
            },
            on:pointer_move = move |ev| {
                if dragging.get_untracked() {
                    set_from(ev.position.x.0);
                }
            },
            on:pointer_up = move |ev| {
                if dragging.get_untracked() {
                    ev.release_pointer();
                    dragging.set(false);
                    lab.commit();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                dragging.set(false);
            },
            on:key_down = move |ev| {
                let to = match &ev.key {
                    Key::Named(NamedKey::Home) => 0.0,
                    Key::Named(NamedKey::End) => max,
                    key => {
                        let Some((dx, dy)) = arrow_step(key, ev.modifiers) else { return };
                        lab.channel(channel) + (dx + dy) * channel.step()
                    }
                };
                ev.prevent_default();
                ev.stop_propagation();
                lab.set_channel(channel, to);
                lab.commit();
            }
        ) {
            stack(class = "lab-track__rail") {
                {checker}
                box(class = "lab-track__fill", style:background-image = fill)
            }
            {gamut}
            box(class = "lab-track__thumb", style:left = position)
        }
    }
}
