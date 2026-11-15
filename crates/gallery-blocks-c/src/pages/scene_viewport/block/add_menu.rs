use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::SLOTS;
use super::editor::Editor;
use super::model::Kind;

/// The Add menu: one primitive per item. The shader has four object slots, so once they are
/// full the menu's button is disabled, in place.
#[component]
pub fn AddMenu(editor: Editor) -> impl IntoView {
    let full = Signal::derive_local(move || editor.full());
    // The menu's content is rebuilt each time it opens, so the items are made there.
    let items = move || {
        Kind::ALL
            .into_iter()
            .map(|kind| {
                view! {
                    MenuItem(on_select = Some(UnsyncCallback::new(move |()| editor.add(kind)))) {
                        Lucide(icon = kind.icon())
                        text {{kind.label()}}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };
    let free = move || {
        let free = SLOTS - editor.objects.with(Vec::len);
        match free {
            1 => "Mesh · 1 slot free".to_owned(),
            n => format!("Mesh · {n} slots free"),
        }
    };

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Secondary,
                size = ButtonSize::Sm,
                disabled = full,
                class = "sv-add",
                a11y:label = "Add object"
            ) {
                Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                "Add"
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            DropdownMenuContent(
                class = "sv-add-menu",
                placement = Placement::new(Side::Bottom, Align::Start)
            ) {
                MenuLabel {{free()}}
                {items()}
            }
        }
    }
}
