use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CollapsibleControlled() -> impl IntoView {
    install_stylesheet(
        "example-collapsible-controlled",
        include_str!("controlled.css"),
    );
    let open = RwSignal::new_local(false);
    let toggles = RwSignal::new_local(0_u32);

    view! {
        column(class = "doc-stack") {
            Collapsible(
                open = open,
                on_open_change = UnsyncCallback::new(move |_: bool| toggles.update(|n| *n += 1)),
                class = "collapsible-order"
            ) {
                row(class = "collapsible-order__summary") {
                    column {
                        text(class = "collapsible-order__number") {"Order #4021"}
                        text(class = "collapsible-order__total") {"3 items · $184.00"}
                    }
                    CollapsibleTrigger(class = "collapsible-order__trigger") {
                        text {{move || if open.get() { "Hide items" } else { "Show items" }}}
                        Lucide(icon = lucide::CHEVRON_DOWN, class = "collapsible-order__chevron")
                    }
                }
                CollapsibleContent {
                    column(class = "collapsible-order__lines") {
                        row(class = "collapsible-order__line") {
                            text {"Wireless keyboard"}
                            text {"$89.00"}
                        }
                        row(class = "collapsible-order__line") {
                            text {"USB-C hub"}
                            text {"$59.00"}
                        }
                        row(class = "collapsible-order__line") {
                            text {"Desk mat"}
                            text {"$36.00"}
                        }
                    }
                }
            }
            row(class = "doc-row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| open.update(|open| *open = !*open)
                ) {"Toggle from outside"}
                text(class = "collapsible-order__log") {{move || {
                    format!("open: {} · on_open_change ran {}×", open.get(), toggles.get())
                }}}
            }
        }
    }
}
