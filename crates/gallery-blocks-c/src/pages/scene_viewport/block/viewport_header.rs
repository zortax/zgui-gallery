use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::camera::Camera;
use super::editor::Editor;
use super::model::Shading;

/// The viewport's header, as in Blender: what the view is, and at the end the overlays and
/// projection toggles and the four shading modes. The group speaks strings and the editor keeps
/// an enum, so the group is controlled.
#[component]
pub fn ViewportHeader(editor: Editor) -> impl IntoView {
    let shading = Binding::controlled(
        Signal::derive_local(move || vec![editor.shading.get().key().to_owned()]),
        move |value: Vec<String>| {
            if let Some(mode) = value.first().and_then(|k| Shading::from_key(k)) {
                Editor::put(editor.shading, mode);
            }
        },
    );
    let overlays = Binding::controlled(
        Signal::derive_local(move || editor.overlays.get()),
        move |on: bool| Editor::put(editor.overlays, on),
    );
    let ortho = Binding::controlled(
        Signal::derive_local(move || editor.camera.get().ortho),
        move |on: bool| {
            let camera = editor.camera.get_untracked();
            editor.set_camera(Camera {
                ortho: on,
                ..camera
            });
        },
    );
    let modes = Shading::ALL
        .into_iter()
        .map(|mode| {
            view! {
                Tooltip {
                    TooltipTrigger {
                        ToggleGroupItem(
                            value = mode.key(),
                            label = mode.label(),
                            class = "sv-shading__item"
                        ) {
                            Lucide(icon = mode.icon(), size = IconSize::Sm)
                        }
                    }
                    TooltipContent(class = "sv-tip") {
                        text {{mode.label()}}
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "sv-vhead") {
            text(class = "sv-vhead__view") {{move || view_name(editor.camera.get())}}
            box(class = "sv-spacer")
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = ortho,
                        size = ToggleSize::Sm,
                        label = "Orthographic",
                        class = "sv-vhead__toggle"
                    ) {
                        Lucide(icon = lucide::AXIS_3D, size = IconSize::Sm)
                    }
                }
                TooltipContent(class = "sv-tip") {
                    text {"Orthographic"}
                    Kbd {"5"}
                }
            }
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = overlays,
                        size = ToggleSize::Sm,
                        label = "Overlays",
                        class = "sv-vhead__toggle"
                    ) {
                        Lucide(icon = lucide::LAYERS_2, size = IconSize::Sm)
                    }
                }
                TooltipContent(class = "sv-tip") {
                    text {"Overlays: grid, outline and stats"}
                }
            }
            box(class = "sv-divider")
            ToggleGroup(
                value = shading,
                size = ToggleSize::Sm,
                spacing = 0.5,
                label = "Shading",
                class = "sv-shading"
            ) {
                {modes}
            }
        }
    }
}

/// "Front Orthographic", "User Perspective": a fixed view by its name, any other as the user's.
fn view_name(camera: Camera) -> String {
    let side = camera.aligned().map_or("User", |v| v.label());
    let projection = if camera.ortho {
        "Orthographic"
    } else {
        "Perspective"
    };
    format!("{side} {projection}")
}
