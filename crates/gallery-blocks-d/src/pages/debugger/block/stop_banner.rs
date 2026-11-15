use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::play_eval::{PANIC_MESSAGE, panic_location};
use super::session::{Phase, Reason, Session};

fn paused_title(session: Session) -> String {
    match session.phase.get() {
        Phase::Paused(Reason::Breakpoint(id)) => format!("Paused on breakpoint {id}"),
        Phase::Paused(Reason::Pause) => "Paused".to_owned(),
        _ => "Paused after a step".to_owned(),
    }
}

/// The function and place of the innermost frame with source, and its line's code.
fn where_now(session: Session) -> (String, String) {
    let stop = session.stop();
    let Some(frame) = stop.frames.get(stop.top_source()) else {
        return (String::new(), String::new());
    };
    let code = frame
        .at
        .map(|(file, line)| file.line_text(line).trim().to_owned())
        .unwrap_or_default();
    (format!("in {} · {}", frame.func, frame.place()), code)
}

/// Why a breakpoint stop happened: how often, and on what condition.
fn hit_note(session: Session) -> String {
    let Phase::Paused(Reason::Breakpoint(id)) = session.phase.get() else {
        return String::new();
    };
    let Some(bp) = session.breakpoints.get(id) else {
        return String::new();
    };
    let times = if bp.hits == 1 {
        "1 time".to_owned()
    } else {
        format!("{} times", bp.hits)
    };
    match bp.condition {
        Some(c) => format!("Hit {times} · if {c}"),
        None => format!("Hit {times}"),
    }
}

/// The reserved strip above the code that says why the program stands where it does.
///
/// Its four faces — paused, running, the panic with its backtrace, and no program — share one
/// cell of fixed height and cross-fade, so the code under the strip never moves when the
/// program panics or a run starts.
#[component]
pub fn StopBanner(session: Session) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let face = move || match session.phase.get() {
        Phase::Running => "running",
        Phase::Paused(Reason::Exception) => "exception",
        Phase::Paused(_) => "paused",
        Phase::Ended(_) => "ended",
    };
    let shows = move |name: &'static str| move || on(face() == name);
    let backtrace = move || -> Vec<(String, String)> {
        let stop = session.stop();
        stop.frames
            .iter()
            .map(|f| (format!("{}::{}", f.module, f.func), f.place()))
            .collect()
    };
    let (line, col) = panic_location();
    let ended = move || match session.phase.get() {
        Phase::Ended(Some(code)) => {
            format!("The process exited with code {code}. Press F5 to start again.")
        }
        _ => "Press F5 to start debugging calc.".to_owned(),
    };

    view! {
        box(class = "dbg-banner", attr:data-face = move || Some(face().to_owned()), a11y:role = {Role::Status}) {
            row(class = "dbg-face dbg-banner__face dbg-banner--paused", attr:data-on = shows("paused")) {
                box(class = "dbg-banner__icon") { Lucide(icon = lucide::CIRCLE_PAUSE) }
                column(class = "dbg-banner__text") {
                    row(class = "dbg-banner__line") {
                        text(class = "dbg-banner__title") {{move || paused_title(session)}}
                        text(class = "dbg-banner__where") {{move || where_now(session).0}}
                    }
                    text(class = "dbg-banner__code") {{move || where_now(session).1}}
                }
                text(class = "dbg-face dbg-banner__note", attr:data-on = move || on(!hit_note(session).is_empty())) {{move || hit_note(session)}}
            }
            row(class = "dbg-face dbg-banner__face dbg-banner--running", attr:data-on = shows("running")) {
                box(class = "dbg-banner__icon") { Spinner() }
                column(class = "dbg-banner__text") {
                    text(class = "dbg-banner__title") {"Running"}
                    text(class = "dbg-banner__detail") {"Pause (F6) breaks in wherever the program has got to."}
                }
            }
            row(class = "dbg-face dbg-banner__face dbg-banner--exception", attr:data-on = shows("exception")) {
                box(class = "dbg-banner__icon") { Lucide(icon = lucide::OCTAGON_ALERT) }
                column(class = "dbg-banner__text") {
                    row(class = "dbg-banner__line") {
                        text(class = "dbg-banner__title") {"Exception has occurred: panic"}
                        text(class = "dbg-banner__where") {{format!("at src/eval.rs:{line}:{col}")}}
                    }
                    text(class = "dbg-banner__message") {{PANIC_MESSAGE}}
                }
                column(class = "dbg-banner__trace", a11y:label = "Backtrace") {
                    {{move || backtrace().into_iter().enumerate().map(|(n, (func, place))| view! {
                        row(class = "dbg-banner__frame") {
                            text(class = "dbg-banner__n") {{format!("{n:>2}")}}
                            text(class = "dbg-banner__func") {{func}}
                            text(class = "dbg-banner__at") {{place}}
                        }
                    }.into_view()).collect::<Vec<_>>()}}
                }
            }
            row(class = "dbg-face dbg-banner__face dbg-banner--ended", attr:data-on = shows("ended")) {
                box(class = "dbg-banner__icon") { Lucide(icon = lucide::CIRCLE_STOP) }
                column(class = "dbg-banner__text") {
                    text(class = "dbg-banner__title") {"Not running"}
                    text(class = "dbg-banner__detail") {{move || ended()}}
                }
            }
        }
    }
}
