use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("range.css");

/// How many products cost $0–25, $25–50 and so on up to $300.
const BUCKETS: [u32; 12] = [4, 9, 16, 22, 31, 27, 19, 14, 11, 7, 4, 2];

/// The middle price of a bucket.
fn middle(bucket: usize) -> f64 {
    bucket as f64 * 25.0 + 12.5
}

#[component]
pub fn SliderRange() -> impl IntoView {
    install_stylesheet("example-slider-range", CSS);
    let low = RwSignal::new_local(40.0);
    let high = RwSignal::new_local(180.0);
    // The parent keeps the two ends apart: neither can cross the other, with a $10 gap.
    let from = Binding::controlled(low, move |next: f64| {
        low.set(next.min(high.get_untracked() - 10.0));
    });
    let to = Binding::controlled(high, move |next: f64| {
        high.set(next.max(low.get_untracked() + 10.0));
    });
    let inside = move |bucket: usize| (low.get()..=high.get()).contains(&middle(bucket));
    let matching = move || {
        (0..BUCKETS.len())
            .filter(|b| inside(*b))
            .map(|b| BUCKETS[b])
            .sum::<u32>()
    };

    view! {
        column(class = "price") {
            row(class = "price__head") {
                text(class = "price__title") {"Price range"}
                text(class = "price__values") {
                    {move || format!("${:.0} – ${:.0}", low.get(), high.get())}
                }
            }
            row(class = "price__bars") {
                {BUCKETS
                    .iter()
                    .enumerate()
                    .map(|(bucket, count)| {
                        view! {
                            box(
                                class = "price__bar",
                                style:height = Some(format!("{}px", 4 + count * 2)),
                                attr:data-in = move || inside(bucket).then(|| "true".to_owned())
                            )
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            column(class = "price__sliders") {
                row(class = "price__row") {
                    text(class = "price__end") {"Min"}
                    Slider(value = from, min = 0.0, max = 300.0, step = 5.0, label = "Minimum")
                }
                row(class = "price__row") {
                    text(class = "price__end") {"Max"}
                    Slider(value = to, min = 0.0, max = 300.0, step = 5.0, label = "Maximum")
                }
            }
            Button(class = "price__apply") {{move || format!("Show {} products", matching())}}
        }
    }
}
