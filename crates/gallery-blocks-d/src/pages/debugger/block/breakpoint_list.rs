use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::breakpoint_row::{BP_ROW, BreakpointRowProps};
use super::breakpoints::Breakpoint;
use super::pane_head::PaneHeadProps;
use super::session::Session;

/// The Breakpoints section: whether a panic stops the program, then every breakpoint in file
/// and line order with its enabled box and its hit count.
///
/// A breakpoint set in the gutter takes its place in the order and the rows after it slide
/// down; one removed slides them back up. "Remove all" is disabled, not hidden, when there are
/// none.
#[component]
pub fn BreakpointList(session: Session) -> impl IntoView {
    let bps = session.breakpoints;
    let none = Signal::derive_local(move || bps.list.with(Vec::is_empty));
    let height = move || Some(format!("{}px", bps.list.with(Vec::len) as f32 * BP_ROW));
    let panics = Binding::controlled(
        Signal::derive_local(move || {
            if bps.panics.get() {
                Checked::Yes
            } else {
                Checked::No
            }
        }),
        move |c: Checked| bps.panics.set(c == Checked::Yes),
    );
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let off = move || on(!bps.active.get());

    view! {
        column(class = "dbg-pane dbg-bps", attr:data-inactive = off) {
            PaneHead(title = "Breakpoints") {
                Tooltip {
                    TooltipTrigger {
                        Toggle(
                            pressed = Binding::controlled(Signal::derive_local(move || !bps.active.get()), move |p: bool| bps.active.set(!p)),
                            size = ToggleSize::Sm,
                            class = "dbg-bps__mute",
                            a11y:label = "Deactivate breakpoints"
                        ) {
                            Lucide(icon = lucide::CIRCLE_OFF)
                        }
                    }
                    TooltipContent {"Deactivate breakpoints"}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "dbg-bps__clear",
                    disabled = none,
                    a11y:label = "Remove all breakpoints",
                    on:click = move |_| bps.remove_all()
                ) {
                    Lucide(icon = lucide::LIST_X)
                }
            }
            box(class = "dbg-pane__body") {
                box(class = "dbg-pane__port") {
                    row(class = "dbg-bp-panic") {
                        Checkbox(checked = panics, class = "dbg-bp__check", a11y:label = "Break on panic")
                        Lucide(icon = lucide::ZAP, size = IconSize::Sm, class = "dbg-bp-panic__icon")
                        text(class = "dbg-bp-panic__label") {"Rust: on panic"}
                    }
                    box(
                        class = "dbg-list dbg-bps__list",
                        style:height = height,
                        a11y:role = {Role::List},
                        a11y:label = "Breakpoints"
                    ) {
                        for bp in move || bps.list.get(), key = |b: &Breakpoint| b.id {
                            BreakpointRow(session = session, id = bp.id)
                        }
                    }
                }
            }
        }
    }
}
