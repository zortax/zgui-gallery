use core::time::Duration;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ButtonLoading() -> impl IntoView {
    let saving = RwSignal::new_local(false);
    let timer = StoredValue::new_local(None::<zgui::view::time::TimeoutHandle>);
    // The window's clock, taken once while the component is built.
    let clock = Timers::current().expect("a body runs in a window");

    view! {
        row(class = "doc-row") {
            Button(
                disabled = saving,
                on:click = move |_| {
                    saving.set(true);
                    // A real application starts its work here; this example only waits.
                    let finish = move || saving.set(false);
                    let done = clock.set_timeout(Duration::from_millis(1800), finish);
                    timer.set_value(Some(done));
                }
            ) {
                if move || saving.get() {
                    Spinner(label = "Saving")
                    "Saving…"
                } else {
                    "Save changes"
                }
            }
            Button(variant = ButtonVariant::Outline, disabled = true) {
                Spinner()
                "Please wait"
            }
        }
    }
}
