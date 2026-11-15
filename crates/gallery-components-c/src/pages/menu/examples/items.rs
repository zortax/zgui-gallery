use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn MenuItems() -> impl IntoView {
    let last = RwSignal::new_local("nothing");
    let chose = move |what: &'static str| UnsyncCallback::new(move |()| last.set(what));

    view! {
        row(class = "doc-row") {
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Outline,
                    class = "menu-items-trigger"
                ) {
                    "File"
                }
                DropdownMenuContent {
                    MenuItem(on_select = chose("New file"), shortcut = "Ctrl+N") {
                        Lucide(icon = lucide::FILE_PLUS)
                        "New file"
                    }
                    MenuItem(on_select = chose("Open"), shortcut = "Ctrl+O") {
                        Lucide(icon = lucide::FOLDER_OPEN)
                        "Open…"
                    }
                    // A MenuShortcut written as a child draws the same as the prop, but the
                    // prop also announces the keystroke as the item's shortcut.
                    MenuItem(on_select = chose("Save")) {
                        Lucide(icon = lucide::SAVE)
                        "Save"
                        MenuShortcut {"Ctrl+S"}
                    }
                    MenuItem(inset = true, on_select = chose("Save as")) {"Save as…"}
                    MenuItem(disabled = true) {
                        Lucide(icon = lucide::PRINTER)
                        "Print (no printer)"
                    }
                    MenuSeparator()
                    MenuItem(destructive = true, on_select = chose("Close without saving")) {
                        Lucide(icon = lucide::X)
                        "Close without saving"
                    }
                }
            }
            Badge(variant = BadgeVariant::Secondary) {
                {move || format!("on_select: {}", last.get())}
            }
        }
    }
}
