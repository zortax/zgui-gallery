use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::repo::{Op, Repo};

/// One toolbar operation: an icon and a word, and a count of commits waiting when there is one.
///
/// While its operation runs, a spinner takes the icon's place in the same stacked cell; the
/// count has a slot of its own that is always laid out and only fades, so neither the button
/// nor anything after it ever changes width.
#[component]
pub fn RemoteButton(
    repo: Repo,
    op: Op,
    icon: &'static str,
    label: &'static str,
    hint: &'static str,
    #[prop(into, default = Signal::stored_local(0))] count: Signal<usize, LocalStorage>,
    disabled: Signal<bool, LocalStorage>,
) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let running = move || repo.op.get() == Some(op);
    let class = format!("gitc-op gitc-op--{}", label.to_lowercase());
    let run = move |_: &mut EventCx<'_, events::Click>| match op {
        Op::Fetch => repo.fetch(),
        Op::Pull => repo.pull(),
        Op::Push => repo.push(),
        Op::Stash => repo.stash(),
        Op::Branch | Op::Checkout => {}
    };
    let spoken = move || match count.get() {
        0 => hint.to_owned(),
        n => format!("{hint}, {n} waiting"),
    };

    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = class,
                    disabled = disabled,
                    a11y:label = move || spoken(),
                    on:click = run
                ) {
                    stack(class = "gitc-swap gitc-op__icon") {
                        box(class = "gitc-swap__face", attr:data-on = move || on(!running())) {
                            Lucide(icon = icon)
                        }
                        // The spinner is a busy status, so it exists only while there is
                        // something to wait for; the icon beside it keeps the cell's size.
                        box(class = "gitc-swap__face", attr:data-on = move || on(running())) {
                            if move || running() {
                                Spinner(label = hint, class = "gitc-op__spinner")
                            } else {}
                        }
                    }
                    text {{label}}
                    text(
                        class = "gitc-op__count",
                        attr:data-on = move || on(count.get() > 0)
                    ) {{move || count.get().min(99).to_string()}}
                }
            }
            TooltipContent {{hint}}
        }
    }
}
