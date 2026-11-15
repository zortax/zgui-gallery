use gallery_kit::icons::{LucideProps, lucide};
use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{Circle, Shape as _};
use zgui::prelude::*;
use zgui::view::FrameHandle;
use zgui::vocab::Timestamp;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// One ball: position and velocity in CSS pixels, a radius and an opacity.
#[derive(Clone, Copy)]
struct Ball {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    r: f64,
    alpha: f32,
}

/// The simulation's handles. All `Copy`, so the frame callback can carry them.
#[derive(Clone, Copy)]
struct Sim {
    balls: StoredValue<Vec<Ball>>,
    bounds: StoredValue<(f64, f64)>,
    seed: StoredValue<u64>,
    /// The one signal the canvas reads: bumped once per simulated frame.
    frame: RwSignal<u64>,
    /// The pending frame request. Dropping it cancels the callback.
    pending: StoredValue<Option<FrameHandle>, LocalStorage>,
}

#[component]
pub fn FrameBalls() -> impl IntoView {
    install_stylesheet("example-motion-frames", include_str!("frames.css"));
    let sim = Sim {
        balls: StoredValue::new(Vec::new()),
        bounds: StoredValue::new((520.0, 240.0)),
        seed: StoredValue::new(7),
        frame: RwSignal::new(0),
        pending: StoredValue::new_local(None),
    };
    for _ in 0..14 {
        sim.add_ball();
    }
    let running = RwSignal::new(true);
    // Listeners have no window scope, so take the window's timers while the body runs.
    let timers = Timers::current();
    let play = move || {
        if let Some(timers) = &timers {
            run(timers.clone(), sim, None);
        }
    };
    play();

    view! {
        column(class = "balls") {
            box(class = "balls__frame") {
                {zgui::elements::canvas().class("balls__canvas").draw(move |cx| {
                    // Reading the frame signal is what redraws the canvas each step.
                    sim.frame.track();
                    // The first runs happen before layout, at zero size.
                    let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
                    if width > 0.0 && height > 0.0 {
                        sim.bounds.set_value((width, height));
                    }
                    sim.balls.with_value(|balls| {
                        for ball in balls {
                            let path = Circle::new((ball.x, ball.y), ball.r).to_path(0.1);
                            let fill = Brush::Inherited { alpha: ball.alpha };
                            cx.scene.push(ShapeBuilder::new(path).fill(fill).build());
                        }
                    });
                })}
            }
            row(class = "doc-row") {
                Button(
                    size = ButtonSize::Sm,
                    on:click = move |_| {
                        if running.get_untracked() {
                            // Dropping the pending request is the whole of pausing.
                            sim.pending.set_value(None);
                        } else {
                            play();
                        }
                        running.update(|r| *r = !*r);
                    }
                ) {
                    {move || if running.get() { "Pause" } else { "Play" }}
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| sim.kick()
                ) {
                    Lucide(icon = lucide::ZAP)
                    "Kick"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| sim.add_ball()
                ) {
                    Lucide(icon = lucide::PLUS)
                    "Ball"
                }
                text(class = "balls__count") {{move || format!("frame {}", sim.frame.get())}}
            }
        }
    }
}

/// Requests the next frame, steps the simulation by the time that really passed, and requests
/// again. Stops when the handle is dropped, by pausing or by unmounting.
fn run(timers: Timers, sim: Sim, last: Option<Timestamp>) {
    let next = timers.clone();
    let handle = timers.request_frame(move |now| {
        // A slow frame is one larger step, not a slower animation.
        let dt = last.map_or(0.0, |last| {
            now.saturating_since(last).as_secs_f64().min(0.05)
        });
        sim.step(dt);
        run(next, sim, Some(now));
    });
    sim.pending.set_value(Some(handle));
}

impl Sim {
    fn step(self, dt: f64) {
        let (width, height) = self.bounds.get_value();
        self.balls.update_value(|balls| {
            for ball in balls {
                ball.vy += 1400.0 * dt;
                ball.x += ball.vx * dt;
                ball.y += ball.vy * dt;
                if ball.x < ball.r || ball.x > width - ball.r {
                    ball.vx = -ball.vx * 0.9;
                    ball.x = ball.x.clamp(ball.r, (width - ball.r).max(ball.r));
                }
                if ball.y > height - ball.r {
                    ball.vy = -ball.vy * 0.86;
                    ball.y = height - ball.r;
                }
            }
        });
        self.frame.update(|n| *n += 1);
    }

    fn kick(self) {
        let mut random = self.random();
        self.balls.update_value(|balls| {
            for ball in balls {
                ball.vy -= 500.0 + random() * 500.0;
                ball.vx += random() * 400.0 - 200.0;
            }
        });
        self.store_seed(&mut random);
    }

    fn add_ball(self) {
        let mut random = self.random();
        let (width, _) = self.bounds.get_value();
        let ball = Ball {
            x: 20.0 + random() * (width - 40.0).max(1.0),
            y: 20.0 + random() * 60.0,
            vx: random() * 360.0 - 180.0,
            vy: random() * -200.0,
            r: 6.0 + random() * 14.0,
            alpha: 0.35 + random() as f32 * 0.65,
        };
        self.balls.update_value(|balls| {
            if balls.len() < 60 {
                balls.push(ball);
            }
        });
        self.store_seed(&mut random);
    }

    /// A small linear congruential generator: deterministic, and enough for a demo.
    fn random(self) -> impl FnMut() -> f64 {
        let mut state = self.seed.get_value();
        move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1_u64 << 53) as f64
        }
    }

    fn store_seed(self, random: &mut impl FnMut() -> f64) {
        self.seed.set_value((random() * u64::MAX as f64) as u64);
    }
}
