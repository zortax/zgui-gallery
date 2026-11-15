use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::darkroom::Darkroom;
use super::data::CATALOGUE;
use super::edit::Edit;
use super::flag_buttons::FlagButtonsProps;
use super::label_picker::LabelPickerProps;
use super::modes::Zoom;
use super::star_rating::StarRatingProps;
use super::tool_button::ToolButtonProps;

/// Marks on the left, the viewer's modes in the middle, history on the right. Every button is
/// always there; the ones that do not apply are disabled.
#[component]
pub fn Toolbar(room: Darkroom) -> impl IntoView {
    let zoom = Binding::controlled(
        Signal::derive_local(move || {
            vec![match room.zoom.get() {
                Zoom::Fit => "fit".to_owned(),
                Zoom::Actual => "actual".to_owned(),
            }]
        }),
        move |value: Vec<String>| match value.first().map(String::as_str) {
            Some("fit") => room.zoom.set(Zoom::Fit),
            Some("actual") => room.zoom.set(Zoom::Actual),
            _ => {}
        },
    );
    let compare = Binding::controlled(
        Signal::derive_local(move || room.compare.get()),
        move |on: bool| room.compare.set(on),
    );
    let cropping = Binding::controlled(
        Signal::derive_local(move || room.cropping.get()),
        move |on: bool| {
            if on != room.cropping.get_untracked() {
                room.toggle_crop();
            }
        },
    );
    let as_shot = move || room.edit() == Edit::as_shot(room.photo());

    view! {
        row(class = "pd-toolbar") {
            row(class = "pd-toolbar__brand") {
                box(class = "pd-toolbar__logo") {
                    Lucide(icon = lucide::APERTURE, size = IconSize::Sm)
                }
                text(class = "pd-toolbar__title") {"Darkroom"}
                text(class = "pd-toolbar__catalogue") {{format!("{CATALOGUE} · Develop")}}
            }
            box(class = "pd-toolbar__divider")
            StarRating(room = room)
            box(class = "pd-toolbar__divider")
            LabelPicker(room = room)
            box(class = "pd-toolbar__divider")
            FlagButtons(room = room)
            spacer()
            ToggleGroup(
                value = zoom,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Zoom",
                disabled = Signal::derive_local(move || room.cropping.get()),
                class = "pd-toolbar__zoom"
            ) {
                ToggleGroupItem(value = "fit", label = "Fit to the viewer") {"Fit"}
                ToggleGroupItem(value = "actual", label = "Actual pixels") {"100%"}
            }
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = compare,
                        variant = ToggleVariant::Outline,
                        size = ToggleSize::Sm,
                        label = "Before and after",
                        class = "pd-toolbar__compare"
                    ) {
                        Lucide(icon = lucide::SQUARE_SPLIT_HORIZONTAL, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Before and after (\\)"}
            }
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = cropping,
                        variant = ToggleVariant::Outline,
                        size = ToggleSize::Sm,
                        label = "Crop",
                        class = "pd-toolbar__crop"
                    ) {
                        Lucide(icon = lucide::CROP, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Crop (R)"}
            }
            box(class = "pd-toolbar__divider")
            ToolButton(
                icon = lucide::UNDO_2,
                label = "Undo",
                class = "pd-toolbar__undo",
                disabled = Signal::derive_local(move || !room.can_undo()),
                on:click = move |_| room.undo()
            )
            ToolButton(
                icon = lucide::REDO_2,
                label = "Redo",
                class = "pd-toolbar__redo",
                disabled = Signal::derive_local(move || !room.can_redo()),
                on:click = move |_| room.redo()
            )
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "pd-toolbar__reset",
                disabled = Signal::derive_local(as_shot),
                on:click = move |_| room.reset_all()
            ) {
                Lucide(icon = lucide::ROTATE_CCW, size = IconSize::Sm)
                "Reset all"
            }
        }
    }
}
