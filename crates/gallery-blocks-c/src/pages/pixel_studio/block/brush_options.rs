use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::studio::Studio;

/// The brush's size, one to four pixels, and the mirror toggle. Tools without a brush disable
/// them in place.
#[component]
pub fn BrushOptions(studio: Studio) -> impl IntoView {
    let off = Signal::derive_local(move || !studio.effective_tool().uses_brush());
    let size = Binding::controlled(
        Signal::derive_local(move || vec![studio.brush.get().to_string()]),
        move |value: Vec<String>| {
            if let Some(size) = value.first().and_then(|v| v.parse::<u8>().ok()) {
                Studio::put(studio.brush, size);
            }
        },
    );
    let mirror = Binding::controlled(
        Signal::derive_local(move || studio.mirror.get()),
        move |on: bool| Studio::put(studio.mirror, on),
    );
    let sizes = (1..=4u8)
        .map(|n| {
            view! {
                ToggleGroupItem(
                    value = n.to_string(),
                    label = format!("{n} px brush"),
                    class = "ps-brush-size__item"
                ) {
                    box(class = "ps-brush-size__dot", attr:data-size = n.to_string())
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "ps-brush-options") {
            text(class = "ps-brush-options__label") {"Size"}
            ToggleGroup(
                value = size,
                size = ToggleSize::Sm,
                variant = ToggleVariant::Outline,
                disabled = off,
                label = "Brush size",
                class = "ps-brush-size"
            ) {
                {sizes}
            }
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = mirror,
                        variant = ToggleVariant::Outline,
                        size = ToggleSize::Sm,
                        disabled = off,
                        label = "Mirror horizontally",
                        class = "ps-brush-options__mirror"
                    ) {
                        Lucide(icon = lucide::FLIP_HORIZONTAL_2, size = IconSize::Sm)
                        text {"Mirror"}
                    }
                }
                TooltipContent(class = "ps-tip") {
                    text {"Paints a mirrored stroke across the centre line"}
                }
            }
        }
    }
}
