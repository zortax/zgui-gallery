use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::lab::Lab;
use super::paint::Format;

/// The context menu of one swatch. The row is the trigger, so a secondary press anywhere on
/// it opens the menu at the pointer.
#[component]
pub fn SwatchMenu(
    lab: Lab,
    id: u32,
    #[prop(attrs)] attrs: Attrs,
    children: Children,
) -> impl IntoView {
    let act = move |action: fn(Lab, u32)| UnsyncCallback::new(move |()| action(lab, id));
    let copy = move |format: Format| {
        UnsyncCallback::new(move |()| {
            if let Some(swatch) = lab.swatch(id) {
                lab.copy(swatch.paint, format);
            }
        })
    };
    let rename = UnsyncCallback::new(move |()| lab.renaming.set(Some(id)));
    let to_background = UnsyncCallback::new(move |()| {
        if let Some(swatch) = lab.swatch(id) {
            lab.background.set(swatch.paint);
        }
    });

    view! {
        ContextMenu {
            ContextMenuTrigger(class = "lab-swatch-slot", {..attrs}) {{children.into_view_once()}}
            ContextMenuContent(class = "lab-swatch-menu") {
                MenuItem(on_select = act(Lab::apply), shortcut = "Enter") {
                    Lucide(icon = lucide::PIPETTE)
                    "Use colour"
                }
                MenuItem(on_select = to_background) {
                    Lucide(icon = lucide::CONTRAST)
                    "Use as contrast background"
                }
                MenuSeparator()
                MenuItem(on_select = copy(Format::Hex)) {
                    Lucide(icon = lucide::HASH)
                    "Copy as hex"
                }
                MenuItem(on_select = copy(Format::Rgb)) {
                    Lucide(icon = lucide::COPY)
                    "Copy as rgb()"
                }
                MenuItem(on_select = copy(Format::Oklch)) {
                    Lucide(icon = lucide::COPY)
                    "Copy as oklch()"
                }
                MenuSeparator()
                MenuItem(on_select = rename, shortcut = "F2") {
                    Lucide(icon = lucide::PENCIL)
                    "Rename"
                }
                MenuItem(on_select = act(Lab::duplicate), shortcut = "Ctrl+D") {
                    Lucide(icon = lucide::COPY_PLUS)
                    "Duplicate"
                }
                MenuItem(destructive = true, on_select = act(Lab::delete), shortcut = "Del") {
                    Lucide(icon = lucide::TRASH_2)
                    "Delete"
                }
            }
        }
    }
}
