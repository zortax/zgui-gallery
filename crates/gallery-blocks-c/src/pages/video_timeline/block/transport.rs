use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor::Editor;
use super::kinds::Marks;
use super::pointer::flag;
use super::timecode;
use super::tool_button::ToolButtonProps;

/// A mark's timecode, or dashes of the same width when it is not set.
fn mark_text(editor: Editor, pick: fn(&Marks) -> Option<i64>) -> impl Fn() -> String {
    move || {
        editor
            .marks
            .with(pick)
            .map_or_else(|| "--:--:--:--".to_owned(), timecode::record)
    }
}

/// Under the picture: the in and out marks with the length between them, then the transport
/// and the playhead's timecode.
#[component]
pub fn Transport(editor: Editor) -> impl IntoView {
    let playing = move || editor.playing();
    let length = move || {
        let m = editor.marks.get();
        match (m.mark_in, m.mark_out) {
            (Some(a), Some(b)) => timecode::span(b - a),
            _ => "--:--:--:--".to_owned(),
        }
    };
    view! {
        row(class = "vt-marks") {
            ToolButton(
                icon = lucide::ARROW_RIGHT_TO_LINE,
                label = "Mark in",
                keys = "I",
                class = "vt-marks__in",
                on:click = move |_| editor.mark_in()
            )
            text(class = "vt-marks__tc", a11y:label = "In") {{mark_text(editor, |m| m.mark_in)}}
            row(class = "vt-marks__length") {
                text(class = "vt-marks__label") {"Dur"}
                text(class = "vt-marks__tc", a11y:label = "Marked length") {{move || length()}}
            }
            text(class = "vt-marks__tc", a11y:label = "Out") {{mark_text(editor, |m| m.mark_out)}}
            ToolButton(
                icon = lucide::ARROW_LEFT_TO_LINE,
                label = "Mark out",
                keys = "O",
                class = "vt-marks__out",
                on:click = move |_| editor.mark_out()
            )
        }
        row(class = "vt-transport") {
            ToolButton(
                icon = lucide::REWIND,
                label = "Play backwards, faster each press",
                keys = "J",
                class = "vt-transport__back",
                on:click = move |_| editor.shuttle(false)
            )
            ToolButton(
                icon = lucide::STEP_BACK,
                label = "Previous frame",
                keys = "←",
                on:click = move |_| editor.step(-1)
            )
            Button(
                variant = ButtonVariant::Secondary,
                size = ButtonSize::IconSm,
                class = "vt-transport__play",
                attr:data-playing = move || flag(playing()),
                a11y:label = move || if playing() { "Stop" } else { "Play" },
                on:click = move |_| editor.toggle_play()
            ) {
                // Play and pause share one cell, so the button never changes size.
                stack(class = "vt-swap") {
                    box(class = "vt-swap__item", attr:data-shown = move || flag(!playing())) {
                        Lucide(icon = lucide::PLAY, size = IconSize::Sm)
                    }
                    box(class = "vt-swap__item", attr:data-shown = move || flag(playing())) {
                        Lucide(icon = lucide::PAUSE, size = IconSize::Sm)
                    }
                }
            }
            ToolButton(
                icon = lucide::STEP_FORWARD,
                label = "Next frame",
                keys = "→",
                on:click = move |_| editor.step(1)
            )
            ToolButton(
                icon = lucide::FAST_FORWARD,
                label = "Play forwards, faster each press",
                keys = "L",
                class = "vt-transport__forward",
                on:click = move |_| editor.shuttle(true)
            )
            box(class = "vt-timecode", a11y:label = "Playhead") {
                text {{move || timecode::record(editor.playhead.get())}}
            }
        }
    }
}
