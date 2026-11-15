use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::keymap::Keymap;

/// The window's title, where the keybindings are kept, and Undo and Reset All, which stay in
/// place and are disabled when there is nothing to take back.
#[component]
pub fn TitleBar(keymap: Keymap) -> impl IntoView {
    let nothing_to_undo = Signal::derive_local(move || keymap.depth.get() == 0);
    let nothing_changed = Signal::derive_local(move || keymap.user_rows() == 0);

    view! {
        row(class = "keymap-title") {
            box(class = "keymap-title__icon") {
                Lucide(icon = lucide::KEYBOARD, size = IconSize::Md)
            }
            column(class = "keymap-title__text") {
                text(class = "keymap-title__name") {"Keyboard Shortcuts"}
                text(class = "keymap-title__path") {"Acme Code · ~/.config/acme/keybindings.json"}
            }
            spacer()
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Sm,
                        class = "keymap-title__undo",
                        disabled = nothing_to_undo,
                        a11y:keyboard_shortcut = "Ctrl+Z",
                        on:click = move |_| keymap.undo()
                    ) {
                        Lucide(icon = lucide::UNDO_2, size = IconSize::Sm)
                        "Undo"
                    }
                }
                TooltipContent { KbdGroup { Kbd {"Ctrl"} Kbd {"Z"} } }
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "keymap-title__reset",
                disabled = nothing_changed,
                on:click = move |_| keymap.reset_all()
            ) {
                Lucide(icon = lucide::ROTATE_CCW, size = IconSize::Sm)
                "Reset All"
            }
        }
    }
}
