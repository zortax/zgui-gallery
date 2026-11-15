use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn MenuPartsDemo() -> impl IntoView {
    let word_wrap = RwSignal::new_local(true);
    let minimap = RwSignal::new_local(false);
    let indent = RwSignal::new_local("spaces-4".to_owned());

    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Outline, class = "menu-demo-trigger") {
                text {"Editor"}
                Lucide(icon = lucide::CHEVRON_DOWN)
            }
            DropdownMenuContent(class = "menu-demo") {
                // MenuLabel: a heading that is not an item.
                MenuLabel {"Edit"}
                // MenuGroup: items that belong together, named for a reader.
                MenuGroup(label = "History") {
                    MenuItem(shortcut = "Ctrl+Z") {
                        Lucide(icon = lucide::UNDO_2)
                        "Undo"
                    }
                    MenuItem(shortcut = "Ctrl+Shift+Z", disabled = true) {
                        Lucide(icon = lucide::REDO_2)
                        "Redo"
                    }
                }
                MenuSeparator()
                // MenuCheckboxItem: a setting that is on or off.
                MenuCheckboxItem(checked = word_wrap, close_on_select = false) {"Word wrap"}
                MenuCheckboxItem(checked = minimap, close_on_select = false) {"Minimap"}
                MenuSeparator()
                // MenuRadioGroup: one of several.
                MenuLabel(inset = true) {"Indentation"}
                MenuRadioGroup(value = indent, label = "Indentation") {
                    MenuRadioItem(value = "spaces-2") {"2 spaces"}
                    MenuRadioItem(value = "spaces-4") {"4 spaces"}
                    MenuRadioItem(value = "tabs") {"Tabs"}
                }
                MenuSeparator()
                // MenuSub: a nested menu.
                MenuSub {
                    MenuSubTrigger(inset = true, class = "menu-demo-sub") {"Convert case"}
                    MenuSubContent {
                        MenuItem {"UPPERCASE"}
                        MenuItem {"lowercase"}
                        MenuItem {"Title Case"}
                    }
                }
                MenuItem(inset = true, shortcut = "Ctrl+Shift+F") {"Format document"}
                MenuSeparator()
                MenuItem(destructive = true) {
                    Lucide(icon = lucide::TRASH_2)
                    "Delete file"
                }
            }
        }
    }
}
