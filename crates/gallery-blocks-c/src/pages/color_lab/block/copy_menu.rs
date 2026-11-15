use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::lab::Lab;
use super::paint::Format;

/// Copies the colour being edited as hex, `rgb()` or `oklch()`.
#[component]
pub fn CopyMenu(lab: Lab) -> impl IntoView {
    let item = move |format: Format| {
        let copy = UnsyncCallback::new(move |()| lab.copy(lab.paint.get_untracked(), format));
        // The shortcut belongs to whichever format the toolbar lists colours in.
        let shortcut = (lab.format.get_untracked() == format).then(|| "Ctrl+C".to_owned());
        view! {
            MenuItem(on_select = copy, shortcut = shortcut) {
                text(class = "lab-copy__format") {{format.label()}}
                text(class = "lab-copy__value") {{lab.paint.get_untracked().format(format)}}
            }
        }
        .into_view()
    };

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "lab-toolbar__copy"
            ) {
                Lucide(icon = lucide::COPY, size = IconSize::Sm)
                "Copy"
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            DropdownMenuContent(
                class = "lab-copy",
                placement = Placement::new(Side::Bottom, Align::End)
            ) {
                MenuLabel {"Copy colour as"}
                {item(Format::Hex)}
                {item(Format::Rgb)}
                {item(Format::Oklch)}
            }
        }
    }
}
