use zgui::canvas::zgui_color::Color;
use zgui::canvas::{Brush, ShapeBuilder};
use zgui::component;
use zgui::elements::kurbo::{Rect, Shape as _, Stroke};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::FrameHandle;

use super::sprite::SIZE;
use super::studio::Studio;

/// How many dash pixels the ants march a second, and the dash pattern's length.
const SPEED: f64 = 14.0;
const PERIOD: u64 = 8;

/// The ants' clock: a `request_frame` loop that runs only while there is a selection.
#[derive(Copy, Clone)]
struct March {
    phase: RwSignal<u64, LocalStorage>,
    timers: StoredValue<Option<Timers>, LocalStorage>,
    handle: StoredValue<Option<FrameHandle>, LocalStorage>,
}

impl March {
    fn tick(self) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let handle = timers.request_frame(move |now| {
            // The dash moves a whole pixel at a time, so most frames write nothing.
            let phase = (now.since_origin().as_secs_f64() * SPEED) as u64 % PERIOD;
            Studio::put(self.phase, phase);
            self.tick();
        });
        self.handle.set_value(Some(handle));
    }
}

/// The selection's marching ants: a dashed black line over a white one, so it shows on any
/// colour, whose dashes crawl along the edge. A canvas over the sprite draws them.
#[component]
pub fn SelectionAnts(studio: Studio) -> impl IntoView {
    let march = March {
        phase: RwSignal::new_local(0),
        timers: StoredValue::new_local(Timers::current()),
        handle: StoredValue::new_local(None),
    };
    let run = RenderEffect::new(move |_| {
        let selected = studio.selection.with(Option::is_some);
        let running = march.handle.with_value(Option::is_some);
        if selected && !running {
            march.tick();
        } else if !selected && running {
            // Dropping the pending frame stops the loop.
            march.handle.set_value(None);
        }
    });
    on_cleanup_local(move || drop(run));

    zgui::elements::canvas()
        .class("ps-ants")
        .draw(move |cx| {
            let Some(rect) = studio.selection.get() else {
                return;
            };
            let phase = march.phase.get();
            let cell = f64::from(cx.size.width.0) / SIZE as f64;
            let edge = Rect::new(
                f64::from(rect.x) * cell + 0.5,
                f64::from(rect.y) * cell + 0.5,
                f64::from(rect.x + rect.w) * cell - 0.5,
                f64::from(rect.y + rect.h) * cell - 0.5,
            );
            cx.scene.push(
                ShapeBuilder::new(edge.to_path(0.1))
                    .stroke_styled(
                        Brush::Solid(Color::srgb(1.0, 1.0, 1.0, 1.0)),
                        Stroke::new(1.0),
                    )
                    .build(),
            );
            let dashes = Stroke::new(1.0).with_dashes(-(phase as f64), [4.0, 4.0]);
            cx.scene.push(
                ShapeBuilder::new(edge.to_path(0.1))
                    .stroke_styled(Brush::Solid(Color::srgb(0.06, 0.05, 0.1, 1.0)), dashes)
                    .build(),
            );
        })
        .into_view()
}
