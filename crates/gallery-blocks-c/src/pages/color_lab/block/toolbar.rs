use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::color::Hsv;
use super::copy_menu::CopyMenuProps;
use super::data::PALETTE;
use super::lab::Lab;
use super::paint::{Format, Paint};
use super::tool_button::ToolButtonProps;

/// Undo and redo, adding to the library, a random colour, copying, and the format colours
/// are listed in.
#[component]
pub fn Toolbar(lab: Lab) -> impl IntoView {
    // The format group speaks strings and the lab keeps an enum, so the group is controlled,
    // and pressing the active item leaves it pressed.
    let format = Binding::controlled(
        Signal::derive_local(move || vec![lab.format.get().key().to_owned()]),
        move |value: Vec<String>| {
            if let Some(format) = value.first().and_then(|key| Format::from_key(key)) {
                lab.format.set(format);
            }
        },
    );
    // Random colours walk the hue circle by the golden angle, so neighbours never repeat.
    let rolls = StoredValue::new_local(0u32);
    let roll = move || {
        let n = rolls.get_value() + 1;
        rolls.set_value(n);
        let hsv = Hsv {
            h: (f64::from(n) * 137.508 + 18.0) % 360.0,
            s: 0.55 + f64::from(n * 7 % 5) * 0.08,
            v: 0.72 + f64::from(n * 3 % 4) * 0.07,
        };
        lab.pick(Paint::new(hsv.to_rgb(), 1.0));
    };

    view! {
        row(class = "lab-toolbar") {
            row(class = "lab-toolbar__brand") {
                box(class = "lab-toolbar__logo") {
                    Lucide(icon = lucide::PALETTE, size = IconSize::Sm)
                }
                text(class = "lab-toolbar__title") {"Color Lab"}
                text(class = "lab-toolbar__file") {{format!("{PALETTE}.palette")}}
            }
            box(class = "lab-toolbar__divider")
            ToolButton(
                icon = lucide::UNDO_2,
                label = "Undo",
                disabled = Signal::derive_local(move || !lab.can_undo()),
                on:click = move |_| lab.undo()
            )
            ToolButton(
                icon = lucide::REDO_2,
                label = "Redo",
                disabled = Signal::derive_local(move || !lab.can_redo()),
                on:click = move |_| lab.redo()
            )
            box(class = "lab-toolbar__divider")
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "lab-toolbar__add",
                on:click = move |_| {
                    lab.add_current();
                }
            ) {
                Lucide(icon = lucide::BOOKMARK_PLUS, size = IconSize::Sm)
                "Add swatch"
            }
            ToolButton(icon = lucide::DICES, label = "Random colour", on:click = move |_| roll())
            spacer()
            CopyMenu(lab = lab)
            ToggleGroup(
                value = format,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "List colours as",
                class = "lab-toolbar__format"
            ) {
                ToggleGroupItem(value = "hex", label = "Hex") {"HEX"}
                ToggleGroupItem(value = "rgb", label = "RGB") {"RGB"}
                ToggleGroupItem(value = "oklch", label = "OKLCH") {"OKLCH"}
            }
        }
    }
}
