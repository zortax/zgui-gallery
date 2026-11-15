use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::action_list::ActionListProps;
use super::state::{Runner, Surface};

/// Actions, Ctrl+K: a popover over the footer with everything that can be done to the
/// selected item, searchable, each with its shortcut. The runner holds whether it is open, so
/// Ctrl+K opens it from the field and running an action closes it.
#[component]
pub fn ActionsPopover(runner: Runner) -> impl IntoView {
    // Ctrl+K in the panel closes it, as it opened it.
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if ev.modifiers.control() && ev.key.as_str().is_some_and(|k| k.eq_ignore_ascii_case("k")) {
            runner.toggle_actions();
            ev.prevent_default();
            ev.stop_propagation();
        }
    };

    view! {
        Popover(open = runner.surface_open(Surface::Actions)) {
            PopoverTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "launcher-footer__actions",
                a11y:keyboard_shortcut = "Ctrl+K"
            ) {
                text {"Actions"}
                KbdGroup {
                    Kbd {"Ctrl"}
                    Kbd {"K"}
                }
            }
            PopoverContent(
                placement = Placement::new(Side::Top, Align::End),
                offset = 10.0,
                class = "launcher-actions",
                on:key_down = on_key
            ) {
                ActionList(runner = runner)
            }
        }
    }
}
