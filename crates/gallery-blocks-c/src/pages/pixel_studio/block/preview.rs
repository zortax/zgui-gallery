use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::pointer::flag;
use super::render::{self, Scene};
use super::scrub_field::ScrubFieldProps;
use super::sprite::SIZE;
use super::studio::Studio;
use super::tool_button::ToolButtonProps;

/// The animation at its real speed, at 2× or 4× with every pixel a hard-edged square. Paused,
/// it shows the frame being edited; playing, it loops through the frames at the speed in the
/// FPS field, driven by a `request_frame` loop that stops when it is paused.
#[component]
pub fn Preview(studio: Studio) -> impl IntoView {
    let backdrop = render::checkerboard();
    let scene = Memo::new(move |before: Option<&Scene>| {
        let frame = studio.shown_frame();
        studio
            .sprite
            .with(|sprite| Scene::build(sprite, frame, None, false, before))
    });
    let canvas = zgui::elements::canvas()
        .class("ps-preview__canvas")
        .view_box(0.0, 0.0, SIZE as f32, SIZE as f32)
        .draw(move |cx| scene.with(|scene| render::draw(cx.scene, &backdrop, scene)))
        .into_view();
    let side = move || Some(format!("{}px", SIZE as u32 * studio.play.scale.get()));
    let scale = Binding::controlled(
        Signal::derive_local(move || vec![studio.play.scale.get().to_string()]),
        move |value: Vec<String>| {
            if let Some(scale) = value.first().and_then(|v| v.parse::<u32>().ok()) {
                Studio::put(studio.play.scale, scale);
            }
        },
    );
    let playing = move || studio.play.playing.get();
    let counter = move || {
        let count = studio.frames.with(Vec::len);
        format!("{:02} / {count:02}", studio.shown_frame() + 1)
    };

    view! {
        column(class = "ps-section ps-preview") {
            row(class = "ps-section__head") {
                text(class = "ps-section__title") {"Preview"}
                ToggleGroup(
                    value = scale,
                    size = ToggleSize::Sm,
                    label = "Preview scale",
                    class = "ps-preview__scale"
                ) {
                    ToggleGroupItem(value = "2", label = "Twice the size") {"2×"}
                    ToggleGroupItem(value = "4", label = "Four times the size") {"4×"}
                }
            }
            box(class = "ps-preview__well", attr:data-playing = move || flag(playing())) {
                box(class = "ps-preview__sprite", style:width = side, style:height = side) {
                    {canvas}
                }
            }
            row(class = "ps-preview__controls") {
                ToolButton(
                    icon = lucide::SKIP_BACK,
                    label = "Previous frame",
                    keys = ",",
                    class = "ps-preview__back",
                    on:click = move |_| studio.step_frame(false)
                )
                Button(
                    variant = ButtonVariant::Secondary,
                    size = ButtonSize::IconSm,
                    class = "ps-preview__play",
                    a11y:label = move || if playing() { "Pause" } else { "Play" },
                    on:click = move |_| studio.toggle_play()
                ) {
                    // Play and pause share one cell, so the button never changes size.
                    stack(class = "ps-swap") {
                        box(class = "ps-swap__item", attr:data-shown = move || flag(!playing())) {
                            Lucide(icon = lucide::PLAY, size = IconSize::Sm)
                        }
                        box(class = "ps-swap__item", attr:data-shown = move || flag(playing())) {
                            Lucide(icon = lucide::PAUSE, size = IconSize::Sm)
                        }
                    }
                }
                ToolButton(
                    icon = lucide::SKIP_FORWARD,
                    label = "Next frame",
                    keys = ".",
                    class = "ps-preview__forward",
                    on:click = move |_| studio.step_frame(true)
                )
                ScrubField(
                    value = Signal::derive_local(move || studio.play.fps.get()),
                    set = UnsyncCallback::new(move |fps| studio.set_fps(fps)),
                    done = UnsyncCallback::new(|()| {}),
                    name = "Frames per second",
                    letter = "FPS",
                    min = 1.0,
                    max = 30.0,
                    class = "ps-preview__fps"
                )
                text(class = "ps-preview__counter") {{move || counter()}}
            }
        }
    }
}
