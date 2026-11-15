use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::studio::Studio;
use super::tool_button::ToolButtonProps;

/// The timeline's commands: layers on the left, above the layer column, and frames and the
/// onion skin on the right, above the frames. Buttons that do not apply are disabled in place.
#[component]
pub fn TimelineBar(studio: Studio) -> impl IntoView {
    let onion = Binding::controlled(
        Signal::derive_local(move || studio.onion.get()),
        move |on: bool| Studio::put(studio.onion, on),
    );
    let frame = move || {
        format!(
            "Frame {:02} of {:02}",
            studio.frame.get() + 1,
            studio.frames.with(Vec::len)
        )
    };
    view! {
        row(class = "ps-timeline__bar") {
            row(class = "ps-timeline__layer-tools") {
                ToolButton(
                    icon = lucide::PLUS,
                    label = "New layer",
                    keys = "Shift+N",
                    class = "ps-timeline__add-layer",
                    on:click = move |_| studio.add_layer()
                )
                ToolButton(
                    icon = lucide::TRASH_2,
                    label = "Delete layer",
                    class = "ps-timeline__delete-layer",
                    disabled = Signal::derive_local(move || !studio.can_delete_layer()),
                    on:click = move |_| studio.delete_layer()
                )
                ToolButton(
                    icon = lucide::ARROW_UP,
                    label = "Move layer up",
                    class = "ps-timeline__layer-up",
                    disabled = Signal::derive_local(move || !studio.can_move_layer(true)),
                    on:click = move |_| studio.move_layer(true)
                )
                ToolButton(
                    icon = lucide::ARROW_DOWN,
                    label = "Move layer down",
                    class = "ps-timeline__layer-down",
                    disabled = Signal::derive_local(move || !studio.can_move_layer(false)),
                    on:click = move |_| studio.move_layer(false)
                )
            }
            row(class = "ps-timeline__frame-tools") {
                ToolButton(
                    icon = lucide::PLUS,
                    label = "New empty frame",
                    class = "ps-timeline__add-frame",
                    disabled = Signal::derive_local(move || !studio.can_add_frame()),
                    on:click = move |_| studio.add_frame(false)
                )
                ToolButton(
                    icon = lucide::COPY_PLUS,
                    label = "Duplicate frame",
                    keys = "Alt+N",
                    class = "ps-timeline__copy-frame",
                    disabled = Signal::derive_local(move || !studio.can_add_frame()),
                    on:click = move |_| studio.add_frame(true)
                )
                ToolButton(
                    icon = lucide::TRASH_2,
                    label = "Delete frame",
                    class = "ps-timeline__delete-frame",
                    disabled = Signal::derive_local(move || !studio.can_delete_frame()),
                    on:click = move |_| studio.delete_frame()
                )
                box(class = "ps-toolbar__divider")
                Tooltip {
                    TooltipTrigger {
                        Toggle(
                            pressed = onion,
                            variant = ToggleVariant::Outline,
                            size = ToggleSize::Sm,
                            label = "Onion skin",
                            class = "ps-timeline__onion"
                        ) {
                            Lucide(icon = lucide::LAYERS_2, size = IconSize::Sm)
                            text {"Onion skin"}
                        }
                    }
                    TooltipContent(class = "ps-tip") {
                        text {"Shows the frames before and after, tinted"}
                        Kbd {"F3"}
                    }
                }
                spacer()
                text(class = "ps-timeline__frame") {{move || frame()}}
            }
        }
    }
}
