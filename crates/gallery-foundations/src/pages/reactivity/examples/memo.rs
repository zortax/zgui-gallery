use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn MemoQuarters() -> impl IntoView {
    install_stylesheet("example-reactivity-memo", include_str!("memo.css"));
    let value = RwSignal::new_local(40.0_f64);

    // Re-runs on every write to `value`, but notifies its readers only when the quarter changes.
    let quarter = Memo::new(move |_| (value.get() / 25.0).floor().min(3.0) as u8 + 1);

    // How often each hole below has run. A stored value is read and written without tracking.
    let direct_runs = StoredValue::new(0_u32);
    let memo_runs = StoredValue::new(0_u32);

    view! {
        column(class = "memo") {
            Slider(value = value, max = 100.0, label = "Value", class = "memo__slider")
            row(class = "memo__readouts") {
                column(class = "memo__readout") {
                    text(class = "memo__label") {"A hole that reads value"}
                    {move || {
                        direct_runs.update_value(|runs| *runs += 1);
                        let shown = format!("{:.0}", value.get());
                        let runs = format!("runs: {}", direct_runs.get_value());
                        view! {
                            text(class = "memo__value") {{shown}}
                            text(class = "memo__runs") {{runs}}
                        }
                    }}
                }
                column(class = "memo__readout") {
                    text(class = "memo__label") {"A hole that reads the memo"}
                    {move || {
                        memo_runs.update_value(|runs| *runs += 1);
                        let shown = format!("Quarter {}", quarter.get());
                        let runs = format!("runs: {}", memo_runs.get_value());
                        view! {
                            text(class = "memo__value") {{shown}}
                            text(class = "memo__runs") {{runs}}
                        }
                    }}
                }
            }
        }
    }
}
