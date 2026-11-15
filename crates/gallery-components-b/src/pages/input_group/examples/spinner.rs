use core::time::Duration;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const TAKEN: [&str; 3] = ["admin", "ada", "zgui"];

#[derive(Copy, Clone, PartialEq)]
enum Check {
    Idle,
    Checking,
    Free,
    Taken,
}

#[component]
pub fn InputGroupSpinner() -> impl IntoView {
    let check = RwSignal::new_local(Check::Idle);
    let timer = StoredValue::new_local(None::<zgui::view::time::TimeoutHandle>);
    // The window's clock, taken once while the component is built.
    let clock = Timers::current();
    let on_change = UnsyncCallback::new(move |name: String| {
        if name.is_empty() {
            check.set(Check::Idle);
            timer.set_value(None);
            return;
        }
        check.set(Check::Checking);
        // A real application asks its server here; this example only waits.
        let taken = TAKEN.contains(&name.to_lowercase().as_str());
        let verdict = if taken { Check::Taken } else { Check::Free };
        let done = clock
            .as_ref()
            .map(|clock| clock.set_timeout(Duration::from_millis(700), move || check.set(verdict)));
        timer.set_value(done);
    });

    view! {
        InputGroup(invalid = Signal::derive_local(move || check.get() == Check::Taken)) {
            InputGroupAddon {
                InputGroupText {"@"}
            }
            InputGroupInput(
                placeholder = "Pick a username",
                on_change = on_change,
                a11y:label = "Username",
                class = "username-check" // gallery:hide
            )
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                {move || match check.get() {
                    Check::Idle => AnyView::new(()),
                    Check::Checking => AnyView::new(view! { Spinner(label = "Checking") }),
                    Check::Free => AnyView::new(view! {
                        Lucide(icon = lucide::CIRCLE_CHECK, label = "Available")
                    }),
                    Check::Taken => AnyView::new(view! { InputGroupText {"Taken"} }),
                }}
            }
        }
    }
}
