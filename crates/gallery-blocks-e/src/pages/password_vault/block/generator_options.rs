use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::generator::{Generator, Mode, Recipe};
use super::option_switch::OptionSwitchProps;
use super::vault::Vault;

/// The settings of both kinds of password.
///
/// The two sets share one grid cell and cross-fade when the kind changes, so the popover keeps
/// its size and its buttons keep their place.
#[component]
pub fn GeneratorOptions(vault: Vault) -> impl IntoView {
    let generator = vault.generator;
    let active = move |mode: Mode| move || Some((generator.recipe.get().mode == mode).to_string());

    view! {
        box(class = "vault-gen__options") {
            column(class = "vault-gen__set", attr:data-active = active(Mode::Random)) {
                {count(generator, "Length", "characters", 8.0, 64.0, |r| r.length, |r, n| r.length = n)}
                OptionSwitch(generator = generator, label = "Capital letters (A–Z)", read = |r: &Recipe| r.upper, write = |r: &mut Recipe, on| r.upper = on)
                OptionSwitch(generator = generator, label = "Digits (0–9)", read = |r: &Recipe| r.digits, write = |r: &mut Recipe, on| r.digits = on)
                OptionSwitch(generator = generator, label = "Symbols (!@#$%)", read = |r: &Recipe| r.symbols, write = |r: &mut Recipe, on| r.symbols = on)
            }
            column(class = "vault-gen__set", attr:data-active = active(Mode::Memorable)) {
                {count(generator, "Words", "words", 3.0, 8.0, |r| r.words, |r, n| r.words = n)}
                OptionSwitch(generator = generator, label = "Capitalise words", read = |r: &Recipe| r.capitalise, write = |r: &mut Recipe, on| r.capitalise = on)
                OptionSwitch(generator = generator, label = "Add a digit", read = |r: &Recipe| r.number, write = |r: &mut Recipe, on| r.number = on)
                OptionSwitch(generator = generator, label = "Hyphens between words", read = |r: &Recipe| r.hyphens, write = |r: &mut Recipe, on| r.hyphens = on)
            }
        }
    }
}

/// A count with a slider: the password's length, or how many words it has.
fn count(
    generator: Generator,
    label: &'static str,
    unit: &'static str,
    min: f64,
    max: f64,
    read: fn(&Recipe) -> usize,
    write: fn(&mut Recipe, usize),
) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || read(&generator.recipe.get()) as f64),
        move |n: f64| generator.adjust(|r| write(r, n.round() as usize)),
    );
    let shown = move || format!("{:>2}", read(&generator.recipe.get()));

    view! {
        column(class = "vault-gen__count") {
            row(class = "vault-gen__count-head") {
                text(class = "vault-gen__count-label") {{label}}
                text(class = "vault-gen__count-value") {{move || shown()}}
                text(class = "vault-gen__count-unit") {{unit}}
            }
            Slider(value = value, min = min, max = max, step = 1.0, label = label)
        }
    }
}
