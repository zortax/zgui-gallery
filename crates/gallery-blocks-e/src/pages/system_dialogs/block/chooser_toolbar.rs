use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dialogs::Dialogs;
use super::fs::parent_of;
use super::path_bar::PathBarProps;

/// The row over the list: up a folder, the path bar, and the button that swaps it for a
/// location field. Up stays, disabled, at the top of a tree.
#[component]
pub fn ChooserToolbar(dialogs: Dialogs) -> impl IntoView {
    let chooser = dialogs.chooser;
    let at_top = Signal::derive_local(move || parent_of(chooser.place.get()).is_none());
    let typing = move || Some(chooser.editing.get().to_string());

    view! {
        row(class = "sd-toolbar") {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "sd-toolbar__up",
                disabled = at_top,
                a11y:label = "Up one folder",
                on:click = move |_| {
                    if let Some(parent) = parent_of(chooser.place.get_untracked()) {
                        chooser.go(parent);
                    }
                }
            ) {
                Lucide(icon = lucide::ARROW_UP)
            }
            PathBar(dialogs = dialogs)
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "sd-toolbar__type",
                attr:data-on = typing,
                a11y:label = "Type a location (Ctrl+L)",
                on:click = move |_| chooser.toggle_location()
            ) {
                Lucide(icon = lucide::TEXT_CURSOR_INPUT)
            }
        }
    }
}
