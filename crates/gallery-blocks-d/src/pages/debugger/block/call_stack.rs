use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::follow::keep_row_in_view;
use super::frame_row::{FRAME_ROW, FrameRowProps};
use super::pane_head::PaneHeadProps;
use super::session::{Phase, Reason, Session};
use super::trace::Frame;

/// The thread's state, in words: one of these shows at a time, in one stacked cell.
const STATES: [(&str, &str); 6] = [
    ("running", "Running"),
    ("breakpoint", "Paused on breakpoint"),
    ("step", "Paused on step"),
    ("pause", "Paused"),
    ("exception", "Paused on exception"),
    ("ended", "Not running"),
];

pub fn state_key(phase: Phase) -> &'static str {
    match phase {
        Phase::Running => "running",
        Phase::Paused(Reason::Breakpoint(_)) => "breakpoint",
        Phase::Paused(Reason::Step) => "step",
        Phase::Paused(Reason::Pause) => "pause",
        Phase::Paused(Reason::Exception) => "exception",
        Phase::Ended(_) => "ended",
    }
}

/// The Call Stack section: the thread and its frames, innermost first.
///
/// Selecting a frame shows its locals and moves the editor to its line. The frames are keyed by
/// their call and placed at `index × height`, so a step into a function slides the callers
/// down by one row and a return slides them back up.
#[component]
pub fn CallStack(session: Session) -> impl IntoView {
    let frames = Memo::new(move |_| -> Vec<Frame> {
        if session.live() {
            session.stop().frames.to_vec()
        } else {
            Vec::new()
        }
    });
    // The selected frame is kept in view: a panic stops inside the standard library, and the
    // first frame with source can be several rows down.
    let port = NodeRef::new();
    let follow = RenderEffect::new(move |_| {
        let at = session.frame.get();
        frames.track();
        keep_row_in_view(port, at, FRAME_ROW);
    });
    on_cleanup_local(move || drop(follow));
    let height = move || Some(format!("{}px", frames.with(Vec::len) as f32 * FRAME_ROW));
    let active = move || {
        NodeId(
            session
                .stack_row
                .get()
                .and_then(|n| n.get())
                .map_or(0, |n| n.as_u64()),
        )
    };
    let state = move || state_key(session.phase.get());
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let len = frames.with_untracked(Vec::len);
        let at = session.frame.get_untracked();
        let to = match &ev.key {
            Key::Named(NamedKey::ArrowDown) => (at + 1).min(len.saturating_sub(1)),
            Key::Named(NamedKey::ArrowUp) => at.saturating_sub(1),
            Key::Named(NamedKey::Home) => 0,
            Key::Named(NamedKey::End) => len.saturating_sub(1),
            _ => return,
        };
        session.select_frame(to);
        ev.prevent_default();
        ev.stop_propagation();
    };

    view! {
        column(class = "dbg-pane dbg-stack", attr:data-running = move || on(session.running())) {
            PaneHead(title = "Call Stack")
            row(class = "dbg-thread-row", attr:data-state = move || Some(state().to_owned())) {
                Lucide(icon = lucide::LAYERS, size = IconSize::Sm)
                text(class = "dbg-thread-row__name") {"main"}
                spacer()
                stack(class = "dbg-thread-row__state") {
                    {STATES.iter().map(|(key, words)| view! {
                        text(class = "dbg-face dbg-thread-row__word", attr:data-on = move || on(state() == *key)) {{*words}}
                    }.into_view()).collect::<Vec<_>>()}
                }
            }
            box(class = "dbg-pane__body") {
                box(node_ref = port, class = "dbg-pane__port") {
                    box(
                        class = "dbg-list dbg-stack__list",
                        tabindex = Focus::Sequential,
                        style:height = height,
                        a11y:role = {Role::ListBox},
                        a11y:label = "Call stack",
                        a11y:active_descendant = active,
                        on:key_down = key
                    ) {
                        for frame in move || frames.get(), key = |f: &Frame| f.call {
                            FrameRow(session = session, frames = frames, call = frame.call)
                        }
                    }
                }
                box(class = "dbg-face dbg-pane__empty", attr:data-on = move || on(!session.live())) {
                    Lucide(icon = lucide::LAYERS)
                    text {"No threads: the program is not running."}
                }
            }
        }
    }
}
