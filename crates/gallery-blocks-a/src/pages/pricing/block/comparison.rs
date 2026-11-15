use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{COMPARISON, Offer, PLANS};

/// Every plan side by side, row by row, in sections.
#[component]
pub fn ComparisonTable() -> impl IntoView {
    let mut rows = Vec::new();
    for section in COMPARISON {
        rows.push(
            view! {
                TableRow(class = "pricing-compare__section") {
                    TableCell(class = "pricing-compare__heading") {{section.heading}}
                    TableCell {""}
                    TableCell {""}
                    TableCell {""}
                }
            }
            .into_view(),
        );
        for (feature, offers) in section.rows {
            rows.push(
                view! {
                    TableRow {
                        TableCell(header = true) {{*feature}}
                        {offers
                            .iter()
                            .map(|offer| {
                                view! {
                                    TableCell(align = CellAlign::Center) {
                                        OfferMark(offer = *offer)
                                    }
                                }
                                .into_view()
                            })
                            .collect::<Vec<_>>()}
                    }
                }
                .into_view(),
            );
        }
    }

    view! {
        Table(
            columns = "minmax(0, 2fr) repeat(3, minmax(0, 1fr))",
            label = "Compare plans",
            class = "pricing-compare"
        ) {
            TableHeader {
                TableRow {
                    TableHead {"Features"}
                    {PLANS
                        .iter()
                        .map(|plan| {
                            view! {
                                TableHead(
                                    align = CellAlign::Center,
                                    attr:data-featured = {plan.featured.then(|| "true".to_owned())}
                                ) {{plan.name}}
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
            TableBody {{rows}}
        }
    }
}

/// A tick, a dash for "not included", or a value.
#[component]
fn OfferMark(offer: Offer) -> impl IntoView {
    match offer {
        Offer::Yes => AnyView::new(view! {
            Lucide(
                icon = lucide::CHECK,
                size = IconSize::Sm,
                label = "Included",
                class = "pricing-yes"
            )
        }),
        Offer::No => AnyView::new(view! {
            Lucide(
                icon = lucide::MINUS,
                size = IconSize::Sm,
                label = "Not included",
                class = "pricing-no"
            )
        }),
        Offer::Text(value) => AnyView::new(view! { text(class = "pricing-value") {{value}} }),
    }
}
