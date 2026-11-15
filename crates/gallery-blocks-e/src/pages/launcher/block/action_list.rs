use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::actions::ActionItem;
use super::state::Runner;

/// The actions for the selected item, as a searchable command list headed with its name.
///
/// The popover builds this each time it opens, so it lists what can be done to whatever is
/// selected at that moment.
#[component]
pub fn ActionList(runner: Runner) -> impl IntoView {
    let (title, list) = runner.actions(&runner.current.get_untracked());
    let items = StoredValue::new_local(list);

    view! {
        Command {
            CommandList(label = "Actions", class = "launcher-actions__list") {
                CommandGroup(label = title) {
                    for item in move || items.get_value(), key = |a: &ActionItem| a.action {
                        ActionLine(runner = runner, item = item)
                    }
                }
                CommandEmpty {"No matching actions"}
            }
            CommandInput(placeholder = "Search for actions…", label = "Search actions", class = "launcher-actions__input")
        }
    }
}

/// One action: its icon, its name, and its shortcut in keycaps.
#[component]
fn ActionLine(runner: Runner, item: ActionItem) -> impl IntoView {
    let ActionItem {
        action,
        label,
        icon,
        keys,
        danger,
    } = item;

    view! {
        CommandItem(
            value = format!("{action:?}"),
            text = label.clone(),
            class = "launcher-action",
            attr:data-danger = danger.then(|| "true".to_owned()),
            on_select = UnsyncCallback::new(move |()| runner.run(action))
        ) {
            Lucide(icon = icon, size = IconSize::Sm)
            text(class = "launcher-action__label") {{label.clone()}}
            KbdGroup(class = "launcher-action__keys") {
                for key in move || keys.to_vec(), key = |k: &&str| *k {
                    Kbd {{key}}
                }
            }
        }
    }
}
