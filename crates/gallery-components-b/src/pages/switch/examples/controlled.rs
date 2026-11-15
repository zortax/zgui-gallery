use core::time::Duration;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[derive(Copy, Clone, PartialEq)]
enum Sync {
    Off,
    Connecting,
    On,
}

#[component]
pub fn SwitchControlled() -> impl IntoView {
    install_stylesheet("example-switch-state", CSS);
    let sync = RwSignal::new_local(Sync::Off);
    let timer = StoredValue::new_local(None::<zgui::view::time::TimeoutHandle>);
    // The window's clock, taken once while the component is built.
    let clock = Timers::current();
    // The switch shows on only once the connection is up. While it connects it is disabled
    // and stays off; the parent moves it when the work is done.
    let binding = Binding::controlled(
        Signal::derive_local(move || sync.get() == Sync::On),
        move |on: bool| {
            if !on {
                sync.set(Sync::Off);
                return;
            }
            sync.set(Sync::Connecting);
            // A real application connects here; this example only waits.
            let done = clock.as_ref().map(|clock| {
                clock.set_timeout(Duration::from_millis(1200), move || sync.set(Sync::On))
            });
            timer.set_value(done);
        },
    );
    let connecting = Signal::derive_local(move || sync.get() == Sync::Connecting);

    view! {
        column(class = "doc-stack") {
            row(class = "switch-state") {
                Switch(checked = binding, disabled = connecting, a11y:label = "Calendar sync")
                text {"Sync with Google Calendar"}
                if move || connecting.get() {
                    Spinner(label = "Connecting")
                } else {}
            }
            row(class = "switch-state") {
                text {"state"}
                text(class = "switch-state__value") {
                    {move || match sync.get() {
                        Sync::Off => "off",
                        Sync::Connecting => "connecting…",
                        Sync::On => "on",
                    }}
                }
            }
        }
    }
}
