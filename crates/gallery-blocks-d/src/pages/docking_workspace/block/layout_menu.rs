use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::presets::Preset;
use super::workspace::Workspace;

/// The Layout menu: the four presets as a radio group, and Reset layout. Its trigger names the
/// preset in a slot as wide as the longest name, so switching does not move the menus after it.
#[component]
pub fn LayoutMenu(ws: Workspace) -> impl IntoView {
    let dock = ws.dock;
    let current = Binding::controlled(
        Signal::derive_local(move || dock.preset.get().key().to_owned()),
        move |key: String| {
            if let Some(preset) = Preset::from_key(&key) {
                dock.apply(preset);
            }
        },
    );
    let pristine = Signal::derive_local(move || !dock.modified());
    let names = Preset::ALL
        .into_iter()
        .map(|preset| {
            let on = move || (dock.preset.get() == preset).then(|| "true".to_owned());
            view! { text(class = "dockw-swap__face", attr:data-on = on) {{preset.name()}} }
                .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "dockw-layout-trigger") {
                Lucide(icon = lucide::LAYOUT_TEMPLATE)
                text(class = "dockw-layout-trigger__label") {"Layout"}
                box(class = "dockw-swap dockw-layout-trigger__name") {{names}}
                Lucide(icon = lucide::CHEVRON_DOWN)
            }
            DropdownMenuContent(class = "dockw-menu") {
                MenuRadioGroup(value = current, label = "Layout presets") {
                    MenuLabel {"Presets"}
                    PresetItem(preset = Preset::Default)
                    PresetItem(preset = Preset::Debug)
                    PresetItem(preset = Preset::Writing)
                    PresetItem(preset = Preset::Review)
                }
                MenuSeparator()
                MenuItem(disabled = pristine, on_select = UnsyncCallback::new(move |()| dock.reset())) {
                    Lucide(icon = lucide::ROTATE_CCW)
                    "Reset layout"
                }
            }
        }
    }
}

#[component]
fn PresetItem(preset: Preset) -> impl IntoView {
    view! {
        MenuRadioItem(value = preset.key()) {
            {preset.name()}
            MenuShortcut {{preset.shortcut()}}
        }
    }
}
