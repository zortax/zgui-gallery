//! The Card page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::action::CardWithActionProps;
use examples::basic::CardBasicProps;
use examples::demo::CardDemoProps;
use examples::image::CardWithImageProps;
use examples::notifications::CardNotificationsProps;
use examples::pricing::CardPricingProps;
use examples::stats::CardStatsProps;
use examples::styled::CardStyledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const CARD: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the card's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes, for example a11y:role."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The parts, all optional."
    ),
];

const HEADER: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "CardTitle, CardDescription and an optional CardAction."
    ),
];

const PART: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "The content."),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Card",
            lead = "Displays a card with header, content, and footer.",
            trail = vec!["Components", "Display"],
            crates = vec!["zgui-ui::card"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"], min_height = "420px") {
                CardDemo()
            }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Every part is optional. Each part pads its own sides, so content placed directly in the card, such as an image, runs edge to edge.")
            }
            Section(title = "Examples") {
                Example(title = "Basic", description = "A header, a body and a footer.", files = sources!["examples/basic.rs", "examples/basic.css"]) {
                    CardBasic()
                }
                Example(title = "Header action", description = "A CardAction beside the title.", files = sources!["examples/action.rs", "examples/action.css"]) {
                    CardWithAction()
                }
                Example(title = "Stats", description = "Metric cards with trend badges.", files = sources!["examples/stats.rs", "examples/stats.css"]) {
                    CardStats()
                }
                Example(title = "Pricing", description = "Two plans, one highlighted.", files = sources!["examples/pricing.rs", "examples/pricing.css"]) {
                    CardPricing()
                }
                Example(title = "With image", description = "A full-width cover image with an AspectRatio.", files = sources!["examples/image.rs", "examples/image.css"]) {
                    CardWithImage()
                }
                Example(title = "Notifications", description = "A list of notifications with a footer action.", files = sources!["examples/notifications.rs", "examples/notifications.css"]) {
                    CardNotifications()
                }
                Example(title = "Custom styles", description = "Cards restyled with a class.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    CardStyled()
                }
            }
            Section(title = "API reference") {
                Prose(text = "The card has no variants. To restyle it, double the class (`.my-card.my-card`) so it outranks the component's own rules.")
                PropsTable(props = CARD, caption = "Card")
                PropsTable(props = HEADER, caption = "CardHeader")
                PropsTable(props = PART, caption = "CardTitle · CardDescription · CardAction · CardContent · CardFooter")
            }
            Section(title = "Accessibility") {
                Prose(text = "A card is announced as a group. Set a different role with `a11y:role`, for example for an article preview.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Card {
        CardHeader {
            CardTitle {"Card title"}
            CardDescription {"Card description"}
            CardAction { Button(variant = ButtonVariant::Link) {"Card action"} }
        }
        CardContent { text {"Card content"} }
        CardFooter { Button {"Save"} }
    }
}"#;
