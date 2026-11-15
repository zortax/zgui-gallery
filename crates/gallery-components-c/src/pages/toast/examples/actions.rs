use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToastActions() -> impl IntoView {
    let toasts = use_toaster();
    let archived = RwSignal::new_local(false);
    let draft = RwSignal::new_local(true);

    let archive = move |_: &mut EventCx<'_, events::Click>| {
        archived.set(true);
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("3 conversations archived").action("Undo", move || archived.set(false)),
            );
        }
    };

    let discard = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("Discard the draft?")
                    .description("“Quarterly update” has unsaved changes.")
                    .destructive_action("Discard", move || draft.set(false))
                    .cancel("Keep", || {})
                    .persistent(),
            );
        }
    };

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Button(
                    variant = ButtonVariant::Outline,
                    class = "toast-action-undo",
                    on:click = archive
                ) {
                    "Archive"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    class = "toast-action-discard",
                    disabled = Signal::derive_local(move || !draft.get()),
                    on:click = discard
                ) {
                    "Close draft"
                }
                Button(variant = ButtonVariant::Ghost, on:click = move |_| draft.set(true)) {
                    "Reset"
                }
            }
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Secondary) {
                    {move || if archived.get() { "archived" } else { "in inbox" }}
                }
                Badge(variant = BadgeVariant::Secondary) {
                    {move || if draft.get() { "draft kept" } else { "draft discarded" }}
                }
            }
        }
    }
}
