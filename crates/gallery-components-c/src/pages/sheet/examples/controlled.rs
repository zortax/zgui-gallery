use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[derive(Copy, Clone, PartialEq)]
struct Order {
    id: &'static str,
    customer: &'static str,
    total: &'static str,
    status: &'static str,
}

const ORDERS: &[Order] = &[
    Order {
        id: "#3210",
        customer: "Olivia Martin",
        total: "$42.25",
        status: "Shipped",
    },
    Order {
        id: "#3209",
        customer: "Ava Johnson",
        total: "$74.99",
        status: "Processing",
    },
    Order {
        id: "#3208",
        customer: "Michael Brown",
        total: "$64.75",
        status: "Delivered",
    },
];

#[component]
pub fn SheetControlled() -> impl IntoView {
    install_stylesheet("example-sheet", include_str!("sheet.css"));
    install_stylesheet("example-sheet-controlled", include_str!("controlled.css"));
    let open = RwSignal::new_local(false);
    let selected = RwSignal::new_local(ORDERS[0]);
    let opened = RwSignal::new_local(0_u32);

    let rows = ORDERS
        .iter()
        .map(|order| {
            let order = *order;
            view! {
                row(class = "sheet-orders__row") {
                    text(class = "sheet-orders__id") {{order.id}}
                    text {{order.customer}}
                    spacer()
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        class = "sheet-orders__view",
                        on:click = move |_| {
                            selected.set(order);
                            open.set(true);
                        }
                    ) {
                        "View"
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "sheet-orders") {
            {rows}
            text(class = "sheet-text") {
                {move || format!("The sheet reported {} changes.", opened.get())}
            }
            Sheet(
                open = open,
                on_open_change = UnsyncCallback::new(move |_open: bool| {
                    opened.update(|count| *count += 1);
                })
            ) {
                SheetContent {
                    SheetHeader {
                        SheetTitle {{move || format!("Order {}", selected.get().id)}}
                        SheetDescription {{move || selected.get().customer}}
                    }
                    OrderDetails(order = selected)
                    SheetFooter {
                        SheetClose(variant = ButtonVariant::Outline) {"Close"}
                    }
                }
            }
        }
    }
}

#[component]
fn OrderDetails(order: RwSignal<Order, LocalStorage>) -> impl IntoView {
    view! {
        column(class = "sheet-body") {
            row(class = "sheet-orders__detail") {
                text(class = "sheet-text") {"Status"}
                spacer()
                Badge(variant = BadgeVariant::Secondary) {{move || order.get().status}}
            }
            Separator()
            row(class = "sheet-orders__detail") {
                text(class = "sheet-text") {"Total"}
                spacer()
                text {{move || order.get().total}}
            }
        }
    }
}
