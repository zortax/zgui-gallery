//! The Motion & presence page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::events::TransitionEventsProps;
use examples::frames::FrameBallsProps;
use examples::keyframes::KeyframeEntranceProps;
use examples::presence::PresenceCardProps;
use examples::transitions::TransitionTrackProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Motion & presence",
            lead = "Animate with CSS transitions and keyframes, play exits with Presence, and \
                    use request_frame for motion computed in Rust.",
            trail = vec!["Getting started"],
            crates = vec!["zgui", "zgui-ui-tokens::motion", "zgui-ui-primitives::presence"]
        ) {
            Section(
                title = "Transitions",
                description = "Animate a change of computed style."
            ) {
                Prose(text = "A transition starts when a property it covers gets a new computed \
                              value, whether from a `class:` toggle, an `attr:`, a `var:`, an \
                              inline `style:` or a pseudo-class such as `:hover`. Running \
                              transitions don't touch signals or reactive code.")
                Example(
                    title = "Transition",
                    description = "Move the puck and change the easing. Durations and curves \
                                   come from motion tokens.",
                    files = sources!["examples/transitions.rs", "examples/transitions.css"]
                ) {
                    TransitionTrack()
                }
                RefTable(
                    columns = "minmax(250px, auto) 1fr",
                    head = &["Token", "Value in the default theme"],
                    rows = MOTION_TOKENS,
                    label = "Motion tokens"
                )
                Callout(kind = CalloutKind::Tip, title = "Animate opacity and transform") {
                    Prose(text = "They are the cheapest properties to animate. Other properties \
                                  recompute style and may trigger layout. Give the element a \
                                  resting transform such as `translateX(0px)`.")
                }
            }
            Section(
                title = "Keyframes",
                description = "Entrances and loops."
            ) {
                Prose(text = "A new element has no previous style to transition from, so write \
                              entrances as `@keyframes` on its class. For loops, use \
                              `animation-iteration-count: infinite`. A paused animation doesn't \
                              cause redraws.")
                Example(
                    title = "Staggered entrance and loop",
                    description = "Replay rebuilds the rows with new keys. Each row's delay \
                                   comes from `var:--i`.",
                    files = sources!["examples/keyframes.rs", "examples/keyframes.css"]
                ) {
                    KeyframeEntrance()
                }
            }
            Section(
                title = "Animation events",
                description = "React to animations starting and ending."
            ) {
                Prose(text = "The events are `animation_start`, `animation_iteration`, \
                              `animation_end`, `animation_cancel`, `transition_run`, \
                              `transition_start`, `transition_end` and `transition_cancel`. They \
                              bubble and carry the keyframes name or property. Listen to these \
                              instead of duplicating a CSS duration in a timer.")
                Example(
                    title = "Transition events",
                    description = "Two properties with different durations, each reporting its \
                                   own end.",
                    files = sources!["examples/events.rs", "examples/events.css"]
                ) {
                    TransitionEvents()
                }
            }
            Section(
                title = "Exit animations with Presence",
                description = "Keep content mounted until its exit animation finishes."
            ) {
                Prose(text = "`if` removes a branch immediately, so it can't animate an exit. \
                              `Presence` sets its children's state to `closed`, waits for the \
                              animations on the `surface` element to end, then unmounts them. \
                              Bind `data-state` from `use_presence()` and style \
                              `[data-state=\"closed\"]` in CSS. zgui-ui's overlays use the same \
                              mechanism.")
                Example(
                    title = "Dismissable notice",
                    description = "The exit duration is set only in CSS.",
                    files = sources!["examples/presence.rs", "examples/presence.css"]
                ) {
                    PresenceCard()
                }
                Callout(kind = CalloutKind::Note) {
                    Prose(text = "`use_presence()` only works below `Presence`, so the surface \
                                  is its own component. Exits are force-completed after one \
                                  second.")
                }
            }
            Section(
                title = "Custom animation with request_frame",
                description = "Per-frame motion computed in Rust."
            ) {
                Prose(text = "`request_frame(callback)` runs the callback once in the next \
                              frame with that frame's `Timestamp`. Request again from the \
                              callback to keep animating, and step by the elapsed time. Dropping \
                              the returned `FrameHandle` cancels the request. In a listener, call \
                              `request_frame` on the `Timers::current()` taken in the component \
                              body.")
                Example(
                    title = "Canvas simulation",
                    description = "Bouncing balls, stepped each frame and drawn on a canvas.",
                    files = sources!["examples/frames.rs", "examples/frames.css"]
                ) {
                    FrameBalls()
                }
                Callout(kind = CalloutKind::Warning, title = "Not with timers") {
                    Prose(text = "`set_interval` isn't synced to the display and drifts under \
                                  load. Use it for periodic work, not animation.")
                }
            }
            Section(
                title = "Reduced motion",
                description = "There is no prefers-reduced-motion media feature."
            ) {
                Prose(text = "Detect the preference in Rust. Setting the duration tokens to zero \
                              turns off motion in all components (`Preset::Terminal` does this). \
                              For your own animations, set an attribute on a root element and \
                              select on it.")
                CodeBlock(code = REDUCED, lang = Lang::Rust)
            }
        }
    }
}

const MOTION_TOKENS: &[&[&str]] = &[
    &["--zui-motion-duration-none", "0ms"],
    &["--zui-motion-duration-fast", "100ms: hover tints, presses"],
    &["--zui-motion-duration-normal", "150ms: most state changes"],
    &["--zui-motion-duration-slow", "200ms: overlays opening"],
    &[
        "--zui-motion-duration-slower",
        "300ms: larger surfaces, sheets",
    ],
    &[
        "--zui-motion-duration-slowest",
        "500ms: deliberate, rare motion",
    ],
    &[
        "--zui-motion-ease-standard",
        "cubic-bezier(0.4, 0, 0.2, 1): moving between two states",
    ],
    &[
        "--zui-motion-ease-out",
        "cubic-bezier(0, 0, 0.2, 1): entering",
    ],
    &[
        "--zui-motion-ease-in",
        "cubic-bezier(0.4, 0, 1, 1): leaving",
    ],
    &[
        "--zui-motion-ease-linear",
        "linear: spinners and other loops",
    ],
];

const REDUCED: &str = r#"use zgui_ui_tokens::prelude::*;

// Every duration token at zero: transitions and keyframes finish on their first frame.
let still = |base: Theme| {
    base.with_css(
        "--zui-motion-duration-fast: 0ms; --zui-motion-duration-normal: 0ms;
         --zui-motion-duration-slow: 0ms; --zui-motion-duration-slower: 0ms;
         --zui-motion-duration-slowest: 0ms;",
    )
};

view! {
    ThemeProvider(light = still(Theme::light()), dark = still(Theme::dark())) {
        App()
    }
}"#;
