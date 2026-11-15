use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::studio::Studio;

/// The zoom, as a percentage in a slot of fixed width, and a menu of zoom steps.
#[component]
pub fn ZoomMenu(studio: Studio) -> impl IntoView {
    let act = move |run: fn(Studio)| Some(UnsyncCallback::new(move |()| run(studio)));
    let at = move |zoom: f64| Some(UnsyncCallback::new(move |()| studio.zoom_to(zoom, None)));

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "vc-zoom",
                a11y:label = "Zoom"
            ) {
                text(class = "vc-zoom__value") {{move || studio.camera.get().percent()}}
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            DropdownMenuContent(
                class = "vc-zoom-menu",
                placement = Placement::new(Side::Bottom, Align::End)
            ) {
                MenuItem(on_select = act(|s| s.zoom_step(true)), shortcut = "Ctrl+=") {"Zoom in"}
                MenuItem(on_select = act(|s| s.zoom_step(false)), shortcut = "Ctrl+−") {"Zoom out"}
                MenuSeparator()
                MenuItem(on_select = act(Studio::zoom_to_fit), shortcut = "Shift+1") {"Zoom to fit"}
                MenuItem(on_select = act(Studio::zoom_to_selection), shortcut = "Shift+2") {
                    "Zoom to selection"
                }
                MenuSeparator()
                MenuItem(on_select = at(0.5)) {"50%"}
                MenuItem(on_select = at(1.0), shortcut = "Shift+0") {"100%"}
                MenuItem(on_select = at(2.0)) {"200%"}
            }
        }
    }
}
