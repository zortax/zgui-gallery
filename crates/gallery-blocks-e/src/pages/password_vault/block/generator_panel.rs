use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::generator::Mode;
use super::generator_options::GeneratorOptionsProps;
use super::password_text::PasswordTextProps;
use super::strength_meter::StrengthMeterProps;
use super::vault::{Copied, Vault};

/// The generator: which kind of password, the password itself, how strong it is, the
/// settings, and Copy and Use.
///
/// The popover rebuilds this each time it opens; everything it shows lives in the vault's
/// `Generator`, so it opens on the password it closed on.
#[component]
pub fn GeneratorPanel(vault: Vault) -> impl IntoView {
    let generator = vault.generator;
    let mode = Binding::controlled(
        Signal::derive_local(move || vec![generator.recipe.get().mode.key().to_owned()]),
        move |picked: Vec<String>| {
            let mode = match picked.first().map(String::as_str) {
                Some("memorable") => Mode::Memorable,
                Some("random") => Mode::Random,
                _ => return,
            };
            generator.adjust(|r| r.mode = mode);
        },
    );
    let layer = move |at: usize| {
        let text = Signal::derive_local(move || generator.layers.with(|l| l[at].clone()));
        let front = move || generator.front.get() == at;
        view! {
            box(
                class = "vault-gen__layer",
                attr:data-front = move || front().then(|| "true".to_owned()),
                a11y:hidden = move || !front()
            ) {
                PasswordText(text = text)
            }
        }
        .into_view()
    };
    let bits = Signal::derive_local(move || generator.recipe.get().bits());
    let cannot_use = Signal::derive_local(move || !vault.can_use_generated());
    let copied = move || vault.is_copied(Copied::Generated);

    view! {
        column(class = "vault-gen") {
            row(class = "vault-gen__head") {
                text(class = "vault-gen__title") {"Password generator"}
                ToggleGroup(value = mode, size = ToggleSize::Sm, variant = ToggleVariant::Outline, label = "Kind of password") {
                    ToggleGroupItem(value = "random", class = "vault-gen__mode--random") {"Random"}
                    ToggleGroupItem(value = "memorable", class = "vault-gen__mode--memorable") {"Memorable"}
                }
            }
            // Two layers in one cell: a new password fades in over the old one.
            row(class = "vault-gen__preview") {
                box(class = "vault-gen__layers", a11y:live = zgui::vocab::Live::Polite) {
                    {layer(0)}
                    {layer(1)}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    class = "vault-gen__again",
                    a11y:label = "Generate another",
                    on:click = move |_| generator.regenerate()
                ) {
                    Lucide(icon = lucide::REFRESH_CW)
                }
            }
            StrengthMeter(bits = bits)
            GeneratorOptions(vault = vault)
            row(class = "vault-gen__actions") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    class = "vault-gen__copy",
                    attr:data-on = move || copied().then(|| "true".to_owned()),
                    on:click = move |_| vault.copy(Copied::Generated, generator.current())
                ) {
                    box(class = "vault-swap") {
                        Lucide(icon = lucide::COPY, class = "vault-swap__off")
                        Lucide(icon = lucide::CHECK, class = "vault-swap__on")
                    }
                    "Copy"
                }
                PopoverClose(
                    variant = ButtonVariant::Default,
                    size = ButtonSize::Sm,
                    disabled = cannot_use,
                    class = "vault-gen__use",
                    on:click = move |_| vault.use_generated()
                ) {
                    "Use password"
                }
            }
        }
    }
}
