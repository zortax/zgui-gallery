use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ScrollAreaDemo() -> impl IntoView {
    install_stylesheet("example-scroll-area-demo", include_str!("demo.css"));
    let tags = (1..=50)
        .rev()
        .map(|n| format!("v1.2.0-beta.{n}"))
        .collect::<Vec<_>>();

    view! {
        ScrollArea(label = "Tags", class = "scroll-demo") {
            column(class = "scroll-demo__list") {
                text(class = "scroll-demo__heading") {"Tags"}
                {tags
                    .into_iter()
                    .map(|tag| view! {
                        text(class = "scroll-demo__tag") {{tag}}
                        Separator(class = "scroll-demo__rule")
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}
