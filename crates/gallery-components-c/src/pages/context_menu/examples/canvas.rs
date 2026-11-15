use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ContextMenuCanvas() -> impl IntoView {
    install_stylesheet("example-context-menu-canvas", include_str!("canvas.css"));
    let grid = RwSignal::new_local(true);
    let snap = RwSignal::new_local(false);
    let rulers = RwSignal::new_local(true);
    let zoom = RwSignal::new_local("fit".to_owned());

    view! {
        ContextMenu {
            ContextMenuTrigger {
                box(class = "context-canvas") {
                    if move || grid.get() {
                        GridLines()
                    } else {}
                    text(class = "context-canvas__hint") {
                        {move || format!("Right-click the canvas · zoom: {}", zoom.get())}
                    }
                }
            }
            ContextMenuContent {
                MenuItem(shortcut = "Ctrl+Z") {"Undo"}
                MenuItem(shortcut = "Ctrl+Shift+Z", disabled = true) {"Redo"}
                MenuItem(shortcut = "Ctrl+V", disabled = true) {"Paste"}
                MenuSeparator()
                MenuLabel(inset = true) {"Show"}
                MenuCheckboxItem(checked = grid, close_on_select = false) {"Grid"}
                MenuCheckboxItem(checked = snap, close_on_select = false) {"Snap to grid"}
                MenuCheckboxItem(checked = rulers, close_on_select = false) {"Rulers"}
                MenuSeparator()
                MenuLabel(inset = true) {"Zoom"}
                MenuRadioGroup(value = zoom, label = "Zoom") {
                    MenuRadioItem(value = "fit") {"Fit to window"}
                    MenuRadioItem(value = "100%") {"100%"}
                    MenuRadioItem(value = "200%") {"200%"}
                }
            }
        }
    }
}

/// A 20 px grid behind the canvas content.
#[component]
fn GridLines() -> impl IntoView {
    let cells = (0..21 * 10)
        .map(|_| view! { box(class = "context-canvas__cell") }.into_view())
        .collect::<Vec<_>>();
    view! { box(class = "context-canvas__grid", a11y:hidden = true) {{cells}} }
}
