use zgui::prelude::*;
use zgui::{component, view};

/// Families this application registered, by the name CSS refers to them with.
const FAMILIES: &[(&str, &str)] = &[
    ("Geist", "sans · the default for zgui-ui"),
    ("Inter", "sans · tall x-height"),
    ("Space Grotesk", "grotesque · display"),
    ("Nunito", "rounded sans"),
    ("Newsreader", "serif · with an italic"),
    ("Geist Mono", "mono · the default for code"),
    ("JetBrains Mono", "mono · ligatures"),
    ("VT323", "bitmap · one weight"),
];

#[component]
pub fn FontFamilies() -> impl IntoView {
    install_stylesheet("example-typography-families", include_str!("families.css"));

    view! {
        box(class = "families") {
            {FAMILIES
                .iter()
                .map(|(family, note)| view! {
                    column(class = "family", style:font-family = Some(format!("\"{family}\""))) {
                        text(class = "family__sample") {"Aa"}
                        column(class = "family__text") {
                            text(class = "family__name") {{*family}}
                            text(class = "family__note") {{*note}}
                            row(class = "family__weights") {
                                text(style:font-weight = "400") {"400"}
                                text(style:font-weight = "500") {"500"}
                                text(style:font-weight = "600") {"600"}
                                text(style:font-weight = "700") {"700"}
                            }
                        }
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}
