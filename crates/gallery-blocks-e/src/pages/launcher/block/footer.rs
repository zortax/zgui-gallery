use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::actions::Action;
use super::actions_popover::ActionsPopoverProps;
use super::state::{Current, Mode, Runner};

/// Every verb the primary button can show, so its slot is as wide as the widest of them.
const VERBS: [&str; 8] = [
    "Open",
    "Open Application",
    "Run Command",
    "Open File",
    "Open in Browser",
    "Copy Answer",
    "Paste Emoji",
    "Paste to Firefox",
];

/// The bar along the bottom: where you are, or a toast in its place, and the primary action
/// and Actions with their keys. Every label that changes sits in a stacked slot, so the
/// buttons never move or change size.
#[component]
pub fn Footer(runner: Runner) -> impl IntoView {
    let flag = |on: bool| Some(on.to_string());
    let toasting = move || runner.toast.with(Option::is_some);
    let context = move |mode: Mode| move || flag(!toasting() && runner.mode.get() == mode);
    let verb = move |v: &'static str| move || flag(runner.verb() == v);
    // How much the mode's list shows, in a slot of fixed width.
    let count = move |mode: Mode| {
        let (n, one, many) = match mode {
            Mode::Root => (runner.layout.with(|l| l.order.len()), "result", "results"),
            Mode::Emoji => (
                runner.emoji_layout.with(|l| l.order.len()),
                "emoji",
                "emoji",
            ),
            Mode::Clipboard => (
                runner.clip_layout.with(|l| l.order.len()),
                "entry",
                "entries",
            ),
        };
        format!("{n} {}", if n == 1 { one } else { many })
    };
    let nothing = Signal::derive_local(move || runner.current.with(|c| *c == Current::Nothing));

    view! {
        row(class = "launcher-footer") {
            stack(class = "launcher-footer__context") {
                for mode in move || Mode::ALL.to_vec(), key = |m: &Mode| *m {
                    row(class = "launcher-footer__where", attr:data-shown = context(mode)) {
                        Lucide(icon = mode.icon(), size = IconSize::Sm)
                        text {{mode.title()}}
                        text(class = "launcher-footer__count") {{move || count(mode)}}
                    }
                }
                row(
                    class = "launcher-footer__toast",
                    attr:data-shown = move || flag(toasting()),
                    a11y:live = zgui::vocab::Live::Polite
                ) {
                    Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm)
                    text {{move || runner.toast.with(|t| t.as_ref().map(|t| t.text.clone()).unwrap_or_default())}}
                }
            }
            row(class = "launcher-footer__end") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "launcher-footer__primary",
                    disabled = nothing,
                    a11y:label = move || runner.verb(),
                    a11y:keyboard_shortcut = "Enter",
                    on:click = move |_| runner.run(Action::Primary)
                ) {
                    stack(class = "launcher-footer__verbs") {
                        for v in move || VERBS.to_vec(), key = |v: &&str| *v {
                            text(class = "launcher-footer__verb", attr:data-shown = verb(v)) {{v}}
                        }
                    }
                    Kbd {"↵"}
                }
                box(class = "launcher-footer__rule")
                ActionsPopover(runner = runner)
            }
        }
    }
}
