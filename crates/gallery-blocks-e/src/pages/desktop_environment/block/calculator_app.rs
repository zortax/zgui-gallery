use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::apps::App;
use super::calc::{Calc, Op, Press};
use super::desktop::Desktop;

/// The keypad, row by row: a label, what it does, and its look.
const KEYS: &[(&str, Press, ButtonVariant)] = &[
    ("C", Press::Clear, ButtonVariant::Secondary),
    ("±", Press::Negate, ButtonVariant::Secondary),
    ("%", Press::Percent, ButtonVariant::Secondary),
    ("÷", Press::Op(Op::Divide), ButtonVariant::Default),
    ("7", Press::Digit(7), ButtonVariant::Outline),
    ("8", Press::Digit(8), ButtonVariant::Outline),
    ("9", Press::Digit(9), ButtonVariant::Outline),
    ("×", Press::Op(Op::Multiply), ButtonVariant::Default),
    ("4", Press::Digit(4), ButtonVariant::Outline),
    ("5", Press::Digit(5), ButtonVariant::Outline),
    ("6", Press::Digit(6), ButtonVariant::Outline),
    ("−", Press::Op(Op::Subtract), ButtonVariant::Default),
    ("1", Press::Digit(1), ButtonVariant::Outline),
    ("2", Press::Digit(2), ButtonVariant::Outline),
    ("3", Press::Digit(3), ButtonVariant::Outline),
    ("+", Press::Op(Op::Add), ButtonVariant::Default),
    ("0", Press::Digit(0), ButtonVariant::Outline),
    (".", Press::Point, ButtonVariant::Outline),
    ("=", Press::Equals, ButtonVariant::Default),
];

/// What a typed key does on the keypad, if anything.
fn press_for(key: &Key) -> Option<Press> {
    match key {
        Key::Named(NamedKey::Enter) => Some(Press::Equals),
        Key::Named(NamedKey::Escape | NamedKey::Delete) => Some(Press::Clear),
        Key::Character(c) => match c.as_str() {
            d @ ("0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") => {
                d.parse().ok().map(Press::Digit)
            }
            "." | "," => Some(Press::Point),
            "+" => Some(Press::Op(Op::Add)),
            "-" => Some(Press::Op(Op::Subtract)),
            "*" | "x" => Some(Press::Op(Op::Multiply)),
            "/" => Some(Press::Op(Op::Divide)),
            "%" => Some(Press::Percent),
            "=" => Some(Press::Equals),
            "c" | "C" => Some(Press::Clear),
            _ => None,
        },
        _ => None,
    }
}

/// A pocket calculator: the sum so far, the display, and the keypad, which the keyboard
/// drives too once the window has the focus. Its operators take the accent colour.
#[component]
pub fn CalculatorApp(desktop: Desktop) -> impl IntoView {
    let window = desktop.window(App::Calculator);
    let pad = NodeRef::new();
    window.take_keyboard(move || pad.focus());
    let calc = RwSignal::new_local(Calc::default());
    let keys = KEYS
        .iter()
        .map(|&(label, press, variant)| {
            view! {
                Button(
                    variant = variant,
                    class = "de-calc__key",
                    attr:data-key = label,
                    on:click = move |_| calc.update(|c| c.press(press))
                ) {{label}}
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(
            node_ref = pad,
            class = "de-calc",
            tabindex = Focus::Programmatic,
            on:key_down = move |ev| {
                if let Some(press) = press_for(&ev.key) {
                    ev.prevent_default();
                    calc.update(|c| c.press(press));
                }
            }
        ) {
            column(class = "de-calc__display", a11y:role = {Role::Status}) {
                text(class = "de-calc__tape") {{move || calc.with(|c| c.tape.clone())}}
                text(class = "de-calc__entry") {{move || calc.with(|c| c.entry.clone())}}
            }
            box(class = "de-calc__keys") {{keys}}
        }
    }
}
