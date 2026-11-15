use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

/// Desktop menus hang from the start of their name.
const START: Placement = Placement::new(Side::Bottom, Align::Start);

#[component]
pub fn MenubarEditor() -> impl IntoView {
    install_stylesheet("example-menubar-editor", include_str!("editor.css"));
    let status = RwSignal::new_local(String::from("Ready"));
    let word_wrap = RwSignal::new_local(true);
    let minimap = RwSignal::new_local(false);
    let layout = RwSignal::new_local("split".to_owned());
    let run = move |what: &'static str| UnsyncCallback::new(move |()| status.set(what.into()));

    view! {
        column(class = "menubar-editor") {
            row(class = "menubar-editor__titlebar") {
                Menubar(label = "Main menu", class = "menubar-editor__bar") {
                    MenubarMenu(value = "file") {
                        MenubarTrigger(class = "menubar-editor-file") {"File"}
                        MenubarContent(placement = START) {
                            MenubarItem(shortcut = "Ctrl+N", on_select = run("New file")) {
                                Lucide(icon = lucide::FILE_PLUS)
                                "New File"
                            }
                            MenubarItem(shortcut = "Ctrl+O", on_select = run("Open…")) {
                                Lucide(icon = lucide::FOLDER_OPEN)
                                "Open…"
                            }
                            MenubarSeparator()
                            MenubarItem(shortcut = "Ctrl+S", on_select = run("Saved main.rs")) {
                                Lucide(icon = lucide::SAVE)
                                "Save"
                            }
                            MenubarItem(shortcut = "Ctrl+Shift+S", on_select = run("Save as…")) {
                                "Save As…"
                            }
                            MenubarSeparator()
                            MenubarItem(shortcut = "Ctrl+Q", on_select = run("Quit")) {"Quit"}
                        }
                    }
                    MenubarMenu(value = "edit") {
                        MenubarTrigger {"Edit"}
                        MenubarContent(placement = START) {
                            MenubarLabel {"History"}
                            MenubarItem(shortcut = "Ctrl+Z", on_select = run("Undo")) {
                                Lucide(icon = lucide::UNDO_2)
                                "Undo"
                            }
                            MenubarItem(shortcut = "Ctrl+Y", disabled = true) {
                                Lucide(icon = lucide::REDO_2)
                                "Redo"
                            }
                            MenubarSeparator()
                            MenubarItem(shortcut = "Ctrl+X", on_select = run("Cut")) {"Cut"}
                            MenubarItem(shortcut = "Ctrl+C", on_select = run("Copied")) {"Copy"}
                            MenubarItem(shortcut = "Ctrl+V", on_select = run("Pasted")) {"Paste"}
                        }
                    }
                    MenubarMenu(value = "view") {
                        MenubarTrigger(class = "menubar-editor-view") {"View"}
                        MenubarContent(placement = START) {
                            MenubarCheckboxItem(checked = word_wrap) {"Word Wrap"}
                            MenubarCheckboxItem(checked = minimap) {"Minimap"}
                            MenubarSeparator()
                            MenubarGroup(label = "Layout") {
                                MenubarLabel {"Layout"}
                                MenubarRadioGroup(value = layout, label = "Layout") {
                                    MenubarRadioItem(value = "single") {"Single"}
                                    MenubarRadioItem(value = "split") {"Two Columns"}
                                    MenubarRadioItem(value = "grid") {"Grid (2×2)"}
                                }
                            }
                            MenubarSeparator()
                            MenubarItem(shortcut = "Ctrl+=") {"Zoom In"}
                            MenubarItem(shortcut = "Ctrl+-") {"Zoom Out"}
                        }
                    }
                    MenubarMenu(value = "help") {
                        MenubarTrigger {"Help"}
                        MenubarContent(placement = START) {
                            MenubarItem(on_select = run("Opened the docs")) {"Documentation"}
                            MenubarItem(shortcut = "Ctrl+K Ctrl+S") {"Keyboard Shortcuts"}
                            MenubarSeparator()
                            MenubarItem(on_select = run("zgui-editor 0.1")) {"About"}
                        }
                    }
                }
                spacer()
                text(class = "menubar-editor__title") {"main.rs — zgui-editor"}
                spacer()
            }
            box(class = "menubar-editor__body") {
                text(class = "menubar-editor__code") {"fn main() -> Result<(), zgui::Error> {"}
            }
            row(class = "menubar-editor__status") {
                text {{move || status.get()}}
                spacer()
                text {{move || if word_wrap.get() { "Wrap: on" } else { "Wrap: off" }}}
                text {{move || format!("Layout: {}", layout.get())}}
            }
        }
    }
}
