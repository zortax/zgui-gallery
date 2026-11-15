use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

/// Desktop menus hang from the start of their name.
const START: Placement = Placement::new(Side::Bottom, Align::Start);

#[component]
pub fn MenubarDemo() -> impl IntoView {
    let bookmarks = RwSignal::new_local(false);
    let full_urls = RwSignal::new_local(true);
    let profile = RwSignal::new_local("benoit".to_owned());

    view! {
        Menubar(label = "Browser", class = "menubar-demo") {
            MenubarMenu(value = "file") {
                MenubarTrigger(class = "menubar-demo-file") {"File"}
                MenubarContent(placement = START) {
                    MenubarItem(shortcut = "⌘T") {"New Tab"}
                    MenubarItem(shortcut = "⌘N") {"New Window"}
                    MenubarItem(disabled = true) {"New Incognito Window"}
                    MenubarSeparator()
                    MenuSub {
                        MenuSubTrigger(class = "menubar-demo-share") {"Share"}
                        MenuSubContent {
                            MenubarItem {"Email link"}
                            MenubarItem {"Messages"}
                            MenubarItem {"Notes"}
                        }
                    }
                    MenubarSeparator()
                    MenubarItem(shortcut = "⌘P") {"Print…"}
                }
            }
            MenubarMenu(value = "edit") {
                MenubarTrigger(class = "menubar-demo-edit") {"Edit"}
                MenubarContent(placement = START) {
                    MenubarItem(shortcut = "⌘Z") {"Undo"}
                    MenubarItem(shortcut = "⇧⌘Z") {"Redo"}
                    MenubarSeparator()
                    MenuSub {
                        MenuSubTrigger {"Find"}
                        MenuSubContent {
                            MenubarItem {"Search the web"}
                            MenubarSeparator()
                            MenubarItem {"Find…"}
                            MenubarItem {"Find Next"}
                            MenubarItem {"Find Previous"}
                        }
                    }
                    MenubarSeparator()
                    MenubarItem {"Cut"}
                    MenubarItem {"Copy"}
                    MenubarItem {"Paste"}
                }
            }
            MenubarMenu(value = "view") {
                MenubarTrigger(class = "menubar-demo-view") {"View"}
                MenubarContent(placement = START) {
                    MenubarCheckboxItem(checked = bookmarks) {"Always Show Bookmarks Bar"}
                    MenubarCheckboxItem(checked = full_urls) {"Always Show Full URLs"}
                    MenubarSeparator()
                    MenubarItem(shortcut = "⌘R") {"Reload"}
                    MenubarItem(shortcut = "⇧⌘R", disabled = true) {"Force Reload"}
                    MenubarSeparator()
                    MenubarItem {"Toggle Fullscreen"}
                    MenubarSeparator()
                    MenubarItem {"Hide Sidebar"}
                }
            }
            MenubarMenu(value = "profiles") {
                MenubarTrigger(class = "menubar-demo-profiles") {"Profiles"}
                MenubarContent(placement = START) {
                    MenubarRadioGroup(value = profile, label = "Profile") {
                        MenubarRadioItem(value = "andy") {"Andy"}
                        MenubarRadioItem(value = "benoit") {"Benoit"}
                        MenubarRadioItem(value = "luis") {"Luis"}
                    }
                    MenubarSeparator()
                    MenubarItem {"Edit…"}
                    MenubarSeparator()
                    MenubarItem {"Add Profile…"}
                }
            }
        }
    }
}
