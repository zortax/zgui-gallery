use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::run::Step;
use super::session::{Phase, Session};
use super::tool_button::ToolButtonProps;

/// Start, Continue and Pause: one cell, three faces.
///
/// The faces are stacked and only the one that applies is visible, so the cell is as wide as
/// the widest and the step buttons beside it never move. One tooltip serves the cell and names
/// the face that shows.
#[component]
fn RunSlot(session: Session) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let ended = move || matches!(session.phase.get(), Phase::Ended(_));
    let tip = move || match session.phase.get() {
        Phase::Running => ("Pause", "F6"),
        Phase::Paused(_) => ("Continue", "F5"),
        Phase::Ended(_) => ("Start debugging", "F5"),
    };

    view! {
        Tooltip {
            TooltipTrigger {
                stack(class = "dbg-run") {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "dbg-face dbg-run__face dbg-run__start",
                        attr:data-on = move || on(ended()),
                        a11y:label = "Start debugging",
                        on:click = move |_| session.resume()
                    ) {
                        Lucide(icon = lucide::BUG_PLAY)
                    }
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "dbg-face dbg-run__face dbg-run__continue",
                        attr:data-on = move || on(session.paused()),
                        a11y:label = "Continue",
                        on:click = move |_| session.resume()
                    ) {
                        Lucide(icon = lucide::PLAY)
                    }
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "dbg-face dbg-run__face dbg-run__pause",
                        attr:data-on = move || on(session.running()),
                        a11y:label = "Pause",
                        on:click = move |_| session.pause()
                    ) {
                        Lucide(icon = lucide::PAUSE)
                    }
                }
            }
            TooltipContent {
                row(class = "dbg-tip") {
                    text {{move || tip().0}}
                    Kbd {{move || tip().1}}
                }
            }
        }
    }
}

/// The debug toolbar: run control, the three steps, Restart and Stop. A button that does not
/// apply right now is disabled in place.
#[component]
pub fn DebugControls(session: Session) -> impl IntoView {
    let cannot_step = Signal::derive_local(move || !session.paused());
    let cannot_stop = Signal::derive_local(move || !session.live());
    let step = move |step: Step| UnsyncCallback::new(move |()| session.step(step));

    view! {
        row(class = "dbg-controls", a11y:role = {Role::Toolbar}, a11y:label = "Debug") {
            RunSlot(session = session)
            ToolButton(tip = "Step Over", keys = "F10", class = "dbg-step-over", disabled = cannot_step, on_press = step(Step::Over)) {
                Lucide(icon = lucide::REDO_DOT)
            }
            ToolButton(tip = "Step Into", keys = "F11", class = "dbg-step-into", disabled = cannot_step, on_press = step(Step::Into)) {
                Lucide(icon = lucide::ARROW_DOWN_TO_DOT)
            }
            ToolButton(tip = "Step Out", keys = "Shift+F11", class = "dbg-step-out", disabled = cannot_step, on_press = step(Step::Out)) {
                Lucide(icon = lucide::ARROW_UP_FROM_DOT)
            }
            box(class = "dbg-controls__rule")
            ToolButton(
                tip = "Restart",
                keys = "Ctrl+Shift+F5",
                class = "dbg-restart",
                on_press = UnsyncCallback::new(move |()| session.restart())
            ) {
                Lucide(icon = lucide::ROTATE_CCW)
            }
            ToolButton(
                tip = "Stop",
                keys = "Shift+F5",
                class = "dbg-stop",
                disabled = cannot_stop,
                on_press = UnsyncCallback::new(move |()| session.terminate())
            ) {
                Lucide(icon = lucide::SQUARE)
            }
        }
    }
}
