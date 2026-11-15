use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ChartLive() -> impl IntoView {
    install_stylesheet("example-chart-live", include_str!("live.css"));
    // `series` is a signal: writing it redraws the marks and rescales the axis.
    let samples = RwSignal::new_local(vec![42.0, 55.0, 48.0, 63.0, 58.0, 71.0]);
    let seed = RwSignal::new_local(7_u64);
    let series = Signal::derive_local(move || {
        let points = samples
            .get()
            .into_iter()
            .enumerate()
            .map(|(at, value)| Datum::new(format!("#{}", at + 1), value))
            .collect();
        vec![Series::new("Throughput", points).toned(2)]
    });
    let next = move || {
        seed.update(|s| *s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
        (seed.get_untracked() >> 33) as f64 % 60.0 + 30.0
    };
    // Keep the last twelve samples.
    let add = move || {
        let value = next();
        samples.update(|all| {
            all.push(value);
            if all.len() > 12 {
                all.remove(0);
            }
        });
    };

    view! {
        column(class = "chart-live") {
            row(class = "chart-live__bar") {
                Button(size = ButtonSize::Sm, on:click = move |_| add()) {"Add sample"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| samples.set((0..6).map(|_| next()).collect())
                ) {"Randomize"}
            }
            Chart(
                series = series,
                kind = ChartKind::Area,
                width = 560.0,
                height = 220.0,
                legend = false,
                label = "Requests per second"
            )
        }
    }
}
