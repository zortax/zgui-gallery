use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const FILE: &str = "quarterly-revenue-forecast-final-v7-approved-by-finance.xlsx";

#[component]
pub fn MinWidthZero() -> impl IntoView {
    install_stylesheet("example-layout-min-width", include_str!("min_width.css"));
    let width = RwSignal::new_local(340.0);
    let panel_width = move || Some(format!("{}px", width.get()));

    view! {
        column(class = "minw") {
            Slider(
                value = width,
                min = 220.0,
                max = 560.0,
                label = "Panel width",
                class = "minw__slider"
            )
            row(class = "minw__panels") {
                column(class = "minw__case") {
                    text(class = "minw__title") {"without min-width: 0"}
                    row(class = "minw__panel", style:width = panel_width) {
                        Lucide(icon = lucide::FILE_SPREADSHEET)
                        // A flex item's minimum size is its content's: the long name holds it
                        // open, and the row overflows its panel.
                        column(class = "minw__text") {
                            text(class = "minw__name") {{FILE}}
                            text(class = "minw__meta") {"2.4 MB · edited today"}
                        }
                        Button(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::IconSm,
                            a11y:label = "More"
                        ) {
                            Lucide(icon = lucide::ELLIPSIS)
                        }
                    }
                }
                column(class = "minw__case") {
                    text(class = "minw__title") {"with min-width: 0"}
                    row(class = "minw__panel", style:width = panel_width) {
                        Lucide(icon = lucide::FILE_SPREADSHEET)
                        // `min-width: 0` lets the item shrink, so the name truncates instead.
                        column(class = "minw__text minw__text--fixed") {
                            text(class = "minw__name") {{FILE}}
                            text(class = "minw__meta") {"2.4 MB · edited today"}
                        }
                        Button(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::IconSm,
                            a11y:label = "More"
                        ) {
                            Lucide(icon = lucide::ELLIPSIS)
                        }
                    }
                }
            }
        }
    }
}
