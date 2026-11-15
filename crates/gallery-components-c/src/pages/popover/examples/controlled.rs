use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn PopoverControlled() -> impl IntoView {
    install_stylesheet("example-popover", include_str!("popover.css"));
    let open = RwSignal::new_local(false);
    let changes = RwSignal::new_local(0_u32);

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Popover(
                    open = open,
                    on_open_change = UnsyncCallback::new(move |_open: bool| {
                        changes.update(|count| *count += 1);
                    })
                ) {
                    PopoverTrigger(
                        variant = ButtonVariant::Outline,
                        class = "popover-ctl-trigger"
                    ) {
                        Lucide(icon = lucide::BELL)
                        "Notifications"
                    }
                    PopoverContent(class = "popover-stack") {
                        PopoverHeader {
                            PopoverTitle {"You're all caught up"}
                            PopoverDescription {"New mentions and replies will show up here."}
                        }
                        PopoverClose(variant = ButtonVariant::Secondary, size = ButtonSize::Sm) {
                            "Close"
                        }
                    }
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    class = "popover-ctl-open",
                    on:click = move |_| open.set(true)
                ) {
                    "Open from outside"
                }
            }
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Secondary) {
                    {move || if open.get() { "open" } else { "closed" }}
                }
                Badge(variant = BadgeVariant::Outline) {
                    {move || format!("on_open_change: {}", changes.get())}
                }
            }
        }
    }
}
