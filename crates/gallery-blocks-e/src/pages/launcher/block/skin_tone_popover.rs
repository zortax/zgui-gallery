use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::emoji_data::TONES;
use super::state::{Runner, Surface};

/// The skin tone for hands and gestures, chosen in a popover. The runner holds whether it is
/// open, so Ctrl+T opens it from the field and closing the window closes it.
#[component]
pub fn SkinTonePopover(runner: Runner) -> impl IntoView {
    let hand = move || format!("✋{}", TONES[runner.tone.get()].0);

    view! {
        Popover(open = runner.surface_open(Surface::SkinTone)) {
            PopoverTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "launcher-tone",
                a11y:label = move || format!("Skin tone: {}", TONES[runner.tone.get()].1),
                a11y:keyboard_shortcut = "Ctrl+T"
            ) {
                // A box of its own: emoji differ in width from font to font, and the button
                // must not change size with the tone.
                box(class = "launcher-tone__hand") {
                    text {{move || hand()}}
                }
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            PopoverContent(placement = Placement::new(Side::Bottom, Align::End), class = "launcher-tones") {
                ToneChoices(runner = runner)
            }
        }
    }
}

/// The six tones, each a hand in that tone.
#[component]
fn ToneChoices(runner: Runner) -> impl IntoView {
    view! {
        column(class = "launcher-tones__body") {
            text(class = "launcher-tones__title") {"Skin Tone"}
            row(class = "launcher-tones__row", a11y:role = {Role::RadioGroup}, a11y:label = "Skin tone") {
                for tone in move || (0..TONES.len()).collect::<Vec<_>>(), key = |t: &usize| *t {
                    control(
                        class = "launcher-tones__choice",
                        tabindex = Focus::Sequential,
                        attr:data-on = move || Some((runner.tone.get() == tone).to_string()),
                        a11y:role = {Role::RadioButton},
                        a11y:label = TONES[tone].1,
                        a11y:toggled_on = move || runner.tone.get() == tone,
                        on:click = move |_| {
                            runner.tone.set(tone);
                            runner.surface.set(None);
                            runner.field.focus();
                        }
                    ) {
                        text {{format!("✋{}", TONES[tone].0)}}
                    }
                }
            }
            text(class = "launcher-tones__name") {{move || TONES[runner.tone.get()].1}}
        }
    }
}
