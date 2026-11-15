use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::status::CHECK_CIRCLE;

#[component]
pub fn IconSizes() -> impl IntoView {
    install_stylesheet("example-icons-sizes", include_str!("sizes.css"));
    let sizes = [
        (IconSize::Sm, "Sm · 12px"),
        (IconSize::Md, "Md · 16px"),
        (IconSize::Lg, "Lg · 20px"),
        (IconSize::Xl, "Xl · 24px"),
    ];

    view! {
        column(class = "icon-sizes") {
            row(class = "icon-sizes__row") {
                {sizes
                    .into_iter()
                    .map(|(size, name)| view! {
                        column(class = "icon-sizes__cell") {
                            row(class = "icon-sizes__pair") {
                                Icon(icon = CHECK_CIRCLE, size = size)
                                Lucide(icon = lucide::ROCKET, size = size)
                            }
                            text {{name}}
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
            row(class = "icon-sizes__row") {
                // Any size: `--zui-icon-size` on the icon itself, or a step such as
                // `--zui-icon-md` on a container for every icon below it.
                column(class = "icon-sizes__cell") {
                    row(class = "icon-sizes__pair") {
                        Icon(icon = CHECK_CIRCLE, var:--zui-icon-size = "40px")
                        Lucide(icon = lucide::ROCKET, var:--zui-icon-size = "40px")
                    }
                    text {"on the icon"}
                }
                column(class = "icon-sizes__cell", var:--zui-icon-md = "32px") {
                    row(class = "icon-sizes__pair") {
                        Icon(icon = CHECK_CIRCLE)
                        Lucide(icon = lucide::ROCKET)
                    }
                    text {"on a container"}
                }
            }
        }
    }
}
