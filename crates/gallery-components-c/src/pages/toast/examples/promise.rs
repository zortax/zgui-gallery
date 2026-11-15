use core::time::Duration;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::view::time::TimeoutHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToastPromise() -> impl IntoView {
    let toasts = use_toaster();
    // The window's clock, taken once while the component is built.
    let clock = StoredValue::new_local(Timers::current());
    let timer = StoredValue::new_local(None::<TimeoutHandle>);

    // One toast for the whole run: pushed as Loading, then replaced in place by the outcome.
    let deploy = move |fails: bool| {
        let (Some(toasts), Some(clock)) = (toasts, clock.get_value()) else {
            return;
        };
        let id = toasts.push(
            Toast::new("Deploying acme-web")
                .description("Building 214 modules…")
                .kind(ToastKind::Loading)
                .persistent(),
        );
        // A real application awaits its task here; this example only waits.
        let done = clock.set_timeout(Duration::from_millis(2200), move || {
            let outcome = if fails {
                Toast::new("Deployment failed")
                    .description("Build step exited with code 1.")
                    .kind(ToastKind::Error)
                    .action("Retry", || {})
            } else {
                Toast::new("Deployed to production")
                    .description("acme-web is live at acme.dev.")
                    .kind(ToastKind::Success)
            };
            toasts.replace(id, outcome);
        });
        timer.set_value(Some(done));
    };

    view! {
        row(class = "doc-row") {
            Button(class = "toast-promise-ok", on:click = move |_| deploy(false)) {
                Lucide(icon = lucide::CLOUD)
                "Deploy"
            }
            Button(variant = ButtonVariant::Outline, on:click = move |_| deploy(true)) {
                "Deploy a broken build"
            }
        }
    }
}
