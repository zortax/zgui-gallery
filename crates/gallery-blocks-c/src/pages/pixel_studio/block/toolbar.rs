use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::brush_options::BrushOptionsProps;
use super::camera::{Camera, ZOOMS};
use super::data::FILE;
use super::sprite::SIZE;
use super::studio::Studio;
use super::tool_button::ToolButtonProps;

/// The file, history, the brush's options, the zoom and export. Every control is always there;
/// the ones that do not apply are disabled.
#[component]
pub fn Toolbar(studio: Studio) -> impl IntoView {
    let meta = move || {
        let frames = studio.frames.with(Vec::len);
        let layers = studio.layers.with(Vec::len);
        format!("{SIZE} × {SIZE} · Indexed · {layers} layers · {frames} frames")
    };
    let widest = Camera {
        zoom: ZOOMS[ZOOMS.len() - 1],
        ..Camera::default()
    }
    .percent();
    view! {
        row(class = "ps-toolbar") {
            row(class = "ps-toolbar__brand") {
                box(class = "ps-toolbar__logo") {
                    Lucide(icon = lucide::GRID_2X2, size = IconSize::Sm)
                }
                column(class = "ps-toolbar__titles") {
                    text(class = "ps-toolbar__file") {{FILE}}
                    text(class = "ps-toolbar__meta") {{move || meta()}}
                }
            }
            box(class = "ps-toolbar__divider")
            ToolButton(
                icon = lucide::UNDO_2,
                label = "Undo",
                keys = "Ctrl+Z",
                class = "ps-toolbar__undo",
                disabled = Signal::derive_local(move || !studio.can_undo()),
                on:click = move |_| studio.undo()
            )
            ToolButton(
                icon = lucide::REDO_2,
                label = "Redo",
                keys = "Ctrl+Shift+Z",
                class = "ps-toolbar__redo",
                disabled = Signal::derive_local(move || !studio.can_redo()),
                on:click = move |_| studio.redo()
            )
            box(class = "ps-toolbar__divider")
            BrushOptions(studio = studio)
            spacer()
            row(class = "ps-zoom") {
                ToolButton(
                    icon = lucide::MINUS,
                    label = "Zoom out",
                    keys = "Ctrl+−",
                    class = "ps-zoom__out",
                    disabled = Signal::derive_local(move || !studio.can_zoom(false)),
                    on:click = move |_| studio.zoom_step(false, None)
                )
                Tooltip {
                    TooltipTrigger {
                        Button(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::Sm,
                            class = "ps-zoom__value",
                            a11y:label = "Zoom to fit",
                            on:click = move |_| studio.zoom_to_fit()
                        ) {
                            // The widest zoom sits unseen in the same cell, so the button is
                            // always as wide as it and the buttons beside it never move.
                            stack(class = "ps-zoom__slot") {
                                text(class = "ps-zoom__widest") {{widest}}
                                text {{move || studio.camera.get().percent()}}
                            }
                        }
                    }
                    TooltipContent(class = "ps-tip") {
                        text {"Zoom to fit"}
                        Kbd {"Ctrl+0"}
                    }
                }
                ToolButton(
                    icon = lucide::PLUS,
                    label = "Zoom in",
                    keys = "Ctrl+=",
                    class = "ps-zoom__in",
                    disabled = Signal::derive_local(move || !studio.can_zoom(true)),
                    on:click = move |_| studio.zoom_step(true, None)
                )
            }
            box(class = "ps-toolbar__divider")
            Button(
                variant = ButtonVariant::Default,
                size = ButtonSize::Sm,
                class = "ps-toolbar__export",
                on:click = move |_| studio.export_png()
            ) {
                Lucide(icon = lucide::IMAGE_DOWN, size = IconSize::Sm)
                text {"Export PNG"}
            }
        }
    }
}
