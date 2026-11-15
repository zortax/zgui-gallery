use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::SceneNode;
use super::scrub_field::ScrubFieldProps;
use super::studio::Studio;
use super::workspace::Workspace;

/// The selected node's properties. Every node shows the same three sections, so selecting
/// another one changes values, never the shape of the panel.
#[component]
pub fn Properties(ws: Workspace) -> impl IntoView {
    let studio = ws.studio;
    let node = move || studio.node(studio.selected.get());
    let read = move |pick: fn(&SceneNode) -> f64| {
        Signal::derive_local(move || node().map_or(0.0, |n| pick(&n)))
    };
    let write = move |put: fn(&mut SceneNode, f64)| {
        UnsyncCallback::new(move |to: f64| {
            studio.edit(studio.selected.get_untracked(), |n| put(n, to))
        })
    };
    let opacity = Binding::controlled(read(|n| n.opacity * 100.0), move |to: f64| {
        studio.edit(studio.selected.get_untracked(), |n| n.opacity = to / 100.0);
    });
    let visible = Binding::controlled(
        Signal::derive_local(move || node().is_some_and(|n| n.visible)),
        move |on: bool| studio.edit(studio.selected.get_untracked(), |n| n.visible = on),
    );
    let icon = Signal::derive_local(move || node().map_or(lucide::BOX, |n| n.kind.icon()));

    view! {
        column(class = "dockw-pane") {
            row(class = "dockw-props__head") {
                box(class = "dockw-props__badge") { Lucide(icon = icon) }
                column(class = "dockw-props__who") {
                    text(class = "dockw-props__name") {{move || node().map(|n| n.name)}}
                    text(class = "dockw-props__kind") {{move || node().map(|n| format!("{} · #{}", n.kind.name(), n.id))}}
                }
            }
            column(class = "dockw-props") {
                PropSection(title = "Transform") {
                    row(class = "dockw-props__pair") {
                        ScrubField(label = "X", value = read(|n| n.x), on_change = write(|n, v| n.x = v))
                        ScrubField(label = "Y", value = read(|n| n.y), on_change = write(|n, v| n.y = v))
                    }
                    row(class = "dockw-props__pair") {
                        ScrubField(label = "W", value = read(|n| n.w), min = 1.0, on_change = write(|n, v| n.w = v))
                        ScrubField(label = "H", value = read(|n| n.h), min = 1.0, on_change = write(|n, v| n.h = v))
                    }
                    ScrubField(label = "Rotation", value = read(|n| n.rotation), unit = "°", decimals = 1, step = 0.5, min = -180.0, max = 180.0, on_change = write(|n, v| n.rotation = v))
                }
                PropSection(title = "Appearance") {
                    row(class = "dockw-props__row") {
                        text(class = "dockw-props__label") {"Opacity"}
                        Slider(value = opacity, min = 0.0, max = 100.0, step = 1.0, label = "Opacity", class = "dockw-props__slider")
                        text(class = "dockw-props__num") {{move || format!("{:.0}%", node().map_or(0.0, |n| n.opacity * 100.0))}}
                    }
                    row(class = "dockw-props__row") {
                        text(class = "dockw-props__label") {"Visible"}
                        spacer()
                        Switch(checked = visible, size = SwitchSize::Sm, a11y:label = "Visible")
                    }
                }
                PropSection(title = "Script") {
                    row(class = "dockw-props__row") {
                        Lucide(icon = lucide::FILE_CODE)
                        text(class = "dockw-props__script") {{move || script(studio)}}
                    }
                }
            }
        }
    }
}

fn script(studio: Studio) -> &'static str {
    studio
        .node(studio.selected.get())
        .and_then(|n| n.script)
        .unwrap_or("No script attached")
}

#[component]
fn PropSection(title: &'static str, children: Children) -> impl IntoView {
    view! {
        column(class = "dockw-props__section") {
            text(class = "dockw-props__title") {{title}}
            {children.into_view_once()}
        }
    }
}
