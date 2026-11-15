use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::generator_panel::GeneratorPanelProps;
use super::vault::{Surface, Vault};

/// The password generator, in a popover: from the header on its own, or beside a password
/// field, where "Use" puts the result into that field.
///
/// Both share the generator's state, so a password made in one is waiting in the other. The
/// vault holds whether it is open, so locking closes it.
#[component]
pub fn GeneratorPopover(vault: Vault, compact: bool) -> impl IntoView {
    let surface = if compact {
        Surface::FieldGenerator
    } else {
        Surface::Generator
    };

    view! {
        Popover(open = vault.surface_open(surface)) {
            // The trigger is built inside `Popover`, whose context it opens and closes.
            if move || compact {
                PopoverTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    class = "vault-gen-trigger vault-gen-trigger--field",
                    a11y:label = "Generate a password"
                ) {
                    Lucide(icon = lucide::WAND_SPARKLES)
                }
            } else {
                PopoverTrigger(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    class = "vault-gen-trigger vault-gen-trigger--header"
                ) {
                    Lucide(icon = lucide::WAND_SPARKLES)
                    "Generator"
                }
            }
            PopoverContent(
                placement = Placement::new(Side::Bottom, Align::End),
                class = "vault-gen-popover",
                on:pointer_down = move |_| vault.touch(),
                on:key_down = move |ev| vault.surface_key(ev)
            ) {
                GeneratorPanel(vault = vault)
            }
        }
    }
}
