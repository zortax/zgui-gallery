use zgui::prelude::*;
use zgui::{component, style, view};
use zgui_ui::prelude::*;

// `style!` checks the sheet at compile time, replaces `:scope` with a generated class and
// declares `MeterStyle::CLASS` and `MeterStyle::CSS`. It installs nothing on its own.
style! { pub MeterStyle =>
    ":scope {
        position: relative;
        width: 280px;
        height: 10px;
        border-radius: var(--zui-radius-full);
        background-color: var(--zui-color-muted);
        overflow: hidden;
    }"
    ":scope > .fill {
        height: 100%;
        border-radius: inherit;
        background-color: var(--zui-color-primary);
        transition: width var(--zui-motion-duration-normal) var(--zui-motion-ease-out);
    }"
    ":scope[data-level=\"high\"] > .fill { background-color: var(--zui-color-destructive); }"
}

/// A meter with a sheet of its own. Every meter installs the same sheet under the same name,
/// which costs nothing after the first.
#[component]
fn Meter(#[prop(into)] fraction: Signal<f64, LocalStorage>) -> impl IntoView {
    install_stylesheet("example-meter", MeterStyle::CSS);
    view! {
        box(
            class = MeterStyle::CLASS,
            attr:data-level = move || (fraction.get() > 0.8).then(|| "high".to_owned())
        ) {
            box(class = "fill", style:width = move || Some(format!("{}%", fraction.get() * 100.0)))
        }
    }
}

#[component]
pub fn ScopedMeter() -> impl IntoView {
    let percent = RwSignal::new_local(45.0);
    view! {
        column(class = "doc-stack") {
            Meter(fraction = Signal::derive_local(move || percent.get() / 100.0))
            Slider(value = percent, label = "Fill")
            text {{move || format!("{:.0}%, red past 80%", percent.get())}}
        }
    }
}
