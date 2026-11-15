use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::generator::{Generator, Recipe};

/// One on/off setting of the generator, with its label. Changing it makes a new password.
#[component]
pub fn OptionSwitch(
    generator: Generator,
    label: &'static str,
    read: fn(&Recipe) -> bool,
    write: fn(&mut Recipe, bool),
) -> impl IntoView {
    let switch = NodeRef::new();
    let name = NodeRef::new();
    let checked = Binding::controlled(
        Signal::derive_local(move || read(&generator.recipe.get())),
        move |on: bool| generator.adjust(|r| write(r, on)),
    );

    view! {
        row(class = "vault-gen__switch") {
            Label(node_ref = name, control = switch, class = "vault-gen__switch-label") {{label}}
            Switch(checked = checked, size = SwitchSize::Sm, node_ref = switch, labelled_by = name)
        }
    }
}
