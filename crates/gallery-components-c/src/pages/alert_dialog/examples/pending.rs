use core::time::Duration;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AlertDialogPending() -> impl IntoView {
    let open = RwSignal::new_local(false);
    let revoking = RwSignal::new_local(false);
    let timer = StoredValue::new_local(None::<zgui::view::time::TimeoutHandle>);
    let toasts = use_toaster();
    // The window's clock, taken once while the component is built.
    let clock = StoredValue::new_local(Timers::current());

    let revoke = move |_: &mut EventCx<'_, events::Click>| {
        let Some(clock) = clock.get_value() else {
            return;
        };
        revoking.set(true);
        // A real application starts its request here; this example only waits.
        let done = clock.set_timeout(Duration::from_millis(1500), move || {
            revoking.set(false);
            open.set(false);
            if let Some(toasts) = toasts {
                toasts.push(Toast::new("API key revoked").kind(ToastKind::Success));
            }
        });
        timer.set_value(Some(done));
    };

    view! {
        AlertDialog(open = open) {
            AlertDialogTrigger(variant = ButtonVariant::Outline, class = "alert-pending-trigger") {
                Lucide(icon = lucide::KEY_ROUND)
                "Revoke key"
            }
            AlertDialogContent(dismiss_on_escape = Signal::derive_local(move || !revoking.get())) {
                AlertDialogHeader {
                    AlertDialogTitle {"Revoke production key?"}
                    AlertDialogDescription {
                        "Requests signed with sk_live_…4f2a will start failing immediately."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel(disabled = revoking) {"Cancel"}
                    // A plain Button, not AlertDialogAction: the dialog stays open until the
                    // work is done.
                    Button(
                        variant = ButtonVariant::Destructive,
                        disabled = revoking,
                        on:click = revoke
                    ) {
                        if move || revoking.get() {
                            Spinner(label = "Revoking")
                            "Revoking…"
                        } else {
                            "Revoke key"
                        }
                    }
                }
            }
        }
    }
}
