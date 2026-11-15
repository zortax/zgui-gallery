use core::time::Duration;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::view::time::TimeoutHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("steps.css");

const STEPS: [&str; 3] = ["Install dependencies", "Build release", "Upload artifacts"];

type Timer = StoredValue<Option<TimeoutHandle>, LocalStorage>;
type Clock = StoredValue<Timers, LocalStorage>;

#[component]
pub fn SpinnerSteps() -> impl IntoView {
    install_stylesheet("example-spinner-steps", CSS);
    // How many steps have finished; `None` before the first run.
    let done = RwSignal::new_local(None::<usize>);
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    // The window's clock, taken once while the component is built.
    let clock = StoredValue::new_local(Timers::current().expect("a body runs in a window"));

    let run = move |_: &mut EventCx<'_, events::Click>| {
        done.set(Some(0));
        advance(done, timer, clock);
    };
    let running = Signal::derive_local(move || done.get().is_some_and(|n| n < STEPS.len()));

    view! {
        column(class = "steps") {
            {STEPS
                .iter()
                .enumerate()
                .map(|(index, step)| {
                    let state = move || match done.get() {
                        Some(n) if index < n => "done",
                        Some(n) if index == n => "running",
                        _ => "waiting",
                    };
                    view! {
                        row(class = "steps__row", attr:data-state = move || Some(state().into())) {
                            if move || state() == "running" {
                                Spinner(label = *step)
                            } else {}
                            if move || state() == "done" {
                                Lucide(icon = lucide::CIRCLE_CHECK, class = "steps__done")
                            } else {}
                            if move || state() == "waiting" {
                                Lucide(icon = lucide::CIRCLE_DASHED, class = "steps__waiting")
                            } else {}
                            text {{*step}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
            Button(size = ButtonSize::Sm, class = "steps__run", disabled = running, on:click = run) {
                Lucide(icon = lucide::PLAY)
                "Run pipeline"
            }
        }
    }
}

/// Finishes the current step after a pause and schedules the next one. A real pipeline
/// reports its progress instead.
fn advance(done: RwSignal<Option<usize>, LocalStorage>, timer: Timer, clock: Clock) {
    let next = move || {
        let finished = done.get_untracked().unwrap_or(0) + 1;
        done.set(Some(finished));
        if finished < STEPS.len() {
            advance(done, timer, clock);
        }
    };
    let handle = clock.with_value(|clock| clock.set_timeout(Duration::from_millis(1100), next));
    timer.set_value(Some(handle));
}
