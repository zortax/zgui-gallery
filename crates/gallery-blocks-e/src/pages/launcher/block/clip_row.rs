use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::actions::Action;
use super::clip_icon::ClipIconProps;
use super::clips::Clip;
use super::format::age;
use super::highlighted::HighlightedProps;
use super::latch::hold;
use super::state::Runner;

/// One clipboard entry: what kind it is, its first line, a pin when pinned, and how long ago it
/// was copied. A new entry fades in at its place; one deleted fades where it was.
#[component]
pub fn ClipRow(runner: Runner, clip: Clip) -> impl IntoView {
    let id = clip.id;
    let node = NodeRef::new();
    runner.clip_nodes.update_value(|n| n.push((id, node)));
    on_cleanup_local(move || {
        runner
            .clip_nodes
            .update_value(|n| n.retain(|(i, _)| *i != id))
    });

    let slot = move || runner.clip_layout.with(|l| l.place(id).map(|p| p.y));
    let y = hold(slot, 0.0);
    let transform = move || Some(format!("translateY({}px)", y()));
    let hits = Signal::derive_local(move || {
        runner
            .clip_layout
            .with(|l| l.place(id).map(|p| p.hits.clone()).unwrap_or_default())
    });
    let pinned = move || {
        runner
            .clips
            .with(|c| c.iter().any(|c| c.id == id && c.pinned))
    };
    let selected = move || runner.clip_pick.get() == Some(id);
    let flag = |on: bool| Some(on.to_string());
    let when = age(clip.age);
    let title = clip.title();

    view! {
        row(
            class = "launcher-row launcher-clip",
            node_ref = node,
            style:transform = transform,
            attr:data-hidden = move || flag(slot().is_none()),
            attr:data-selected = move || flag(selected()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = format!("{}: {title}", clip.kind.name()),
            a11y:selected = selected,
            on:pointer_down = |ev| ev.prevent_default(),
            on:click = move |_| runner.clip_pick.set(Some(id)),
            on:double_click = move |_| {
                runner.clip_pick.set(Some(id));
                runner.run(Action::Primary);
            }
        ) {
            ClipIcon(clip = clip.clone())
            Highlighted(text = title.clone(), hits = hits, class = "launcher-row__title launcher-clip__title")
            box(class = "launcher-row__star", attr:data-on = move || flag(pinned())) {
                Lucide(icon = lucide::PIN, size = IconSize::Sm, label = "Pinned")
            }
            text(class = "launcher-acc launcher-clip__age") {{when}}
        }
    }
}
