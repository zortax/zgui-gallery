use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DialogControlled() -> impl IntoView {
    let open = RwSignal::new_local(false);
    // Told only about changes the dialog makes itself: Escape, the scrim, the corner cross and
    // every DialogClose. Writing `open` from outside does not call it.
    let closed_by_dialog = RwSignal::new_local(0_u32);

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Button(class = "dialog-controlled-open", on:click = move |_| open.set(true)) {
                    Lucide(icon = lucide::CLOCK)
                    "Simulate inactivity"
                }
                Badge(variant = BadgeVariant::Secondary) {
                    {move || if open.get() { "open" } else { "closed" }}
                }
                Badge(variant = BadgeVariant::Outline) {
                    {move || format!("on_open_change: {}", closed_by_dialog.get())}
                }
            }
            Dialog(
                open = open,
                on_open_change = UnsyncCallback::new(move |_open: bool| {
                    closed_by_dialog.update(|count| *count += 1);
                })
            ) {
                DialogContent {
                    DialogHeader {
                        DialogTitle {"Your session is about to expire"}
                        DialogDescription {
                            "You have been inactive for 25 minutes. For your security you will \
                             be signed out in 5 minutes."
                        }
                    }
                    DialogFooter {
                        DialogClose(variant = ButtonVariant::Outline) {"Sign out"}
                        Button(on:click = move |_| open.set(false)) {"Stay signed in"}
                    }
                }
            }
        }
    }
}
