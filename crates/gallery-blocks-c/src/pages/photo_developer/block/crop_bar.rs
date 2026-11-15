use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::darkroom::Darkroom;
use super::edit::Crop;
use super::modes::Aspect;
use super::tool_button::ToolButtonProps;

/// The crop's own controls, floating at the top of the viewer while cropping: the shape it is
/// held to, a reset and Done.
#[component]
pub fn CropBar(room: Darkroom) -> impl IntoView {
    // The select speaks strings and the darkroom keeps an enum, so the select is controlled.
    let aspect = Binding::controlled(
        Signal::derive_local(move || room.aspect.get().key().to_owned()),
        move |key: String| {
            if let Some(aspect) = Aspect::ALL.into_iter().find(|a| a.key() == key) {
                room.set_aspect(aspect);
            }
        },
    );

    view! {
        row(
            class = "pd-crop-bar",
            attr:data-shown = move || room.cropping.get().then(|| "true".to_owned())
        ) {
            Select(value = aspect) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Crop aspect", class = "pd-crop-bar__aspect") {
                    Lucide(icon = lucide::RATIO, size = IconSize::Sm)
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "free") {"Free"}
                    SelectItem(value = "original") {"Original 3:2"}
                    SelectItem(value = "square") {"Square 1:1"}
                    SelectItem(value = "wide") {"Wide 16:9"}
                    SelectItem(value = "portrait") {"Portrait 4:5"}
                }
            }
            ToolButton(
                icon = lucide::ROTATE_CCW,
                label = "Reset crop",
                disabled = Signal::derive_local(move || room.edit().crop.is_full()),
                on:click = move |_| {
                    room.set_crop(Crop::FULL);
                    room.commit_as("Reset crop", "");
                }
            )
            Button(size = ButtonSize::Sm, class = "pd-crop-bar__done", on:click = move |_| room.toggle_crop()) {
                Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                "Done"
            }
        }
    }
}
