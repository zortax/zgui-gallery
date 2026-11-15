//! The Design tokens page.

mod active;
mod colors;
mod examples;
mod scales;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use active::ActiveTokens;
use colors::{ColorGroupsProps, RampsProps};
use examples::stat_card::TokenStatCardsProps;
use scales::{
    MotionScaleProps, RadiusScaleProps, ShadowScaleProps, SpacingScaleProps, TypeScaleProps,
};

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    install_stylesheet("gallery-foundations-tokens", include_str!("tokens.css"));
    ActiveTokens::provide();

    view! {
        DocPage(
            title = "Design tokens",
            lead = "Every token in zgui-ui-tokens, shown with its value in the active theme.",
            trail = vec!["Foundations"],
            crates = vec!["zgui-ui-tokens::token"]
        ) {
            Example(
                title = "Token-only styling",
                description = "These cards use tokens for every colour, length and duration.",
                files = sources!["examples/stat_card.rs", "examples/stat_card.css"]
            ) {
                TokenStatCards()
            }
            Section(
                title = "Colour",
                description = "Semantic colours used by components. Each swatch is shown over \
                               the background and foreground colours, so transparency is \
                               visible."
            ) {
                ColorGroups()
            }
            Section(
                title = "Ramps",
                description = "Two twelve-step scales for charts and custom styles. Semantic \
                               colours don't use them."
            ) {
                Ramps()
            }
            Section(
                title = "Spacing",
                description = "Multiples of --zui-space-base."
            ) {
                SpacingScale()
            }
            Section(
                title = "Radius",
                description = "Multiples of --zui-radius-base, plus none and full."
            ) {
                RadiusScale()
            }
            Section(
                title = "Shadow",
                description = "From a subtle edge shadow to the highest surface, plus an inset. \
                               Dark schemes use fainter shadows."
            ) {
                ShadowScale()
            }
            Section(
                title = "Type",
                description = "Seven sizes with matching line heights, four weights, six \
                               tracking steps and two families."
            ) {
                TypeScale()
            }
            Section(
                title = "Motion",
                description = "Hover a row to animate its dot with that duration, or with that \
                               curve over 900 ms."
            ) {
                MotionScale()
                Prose(text = "Themes set the pace of all components through these tokens. \
                              Setting every duration to `0ms` turns motion off.")
                row(class = "doc-row") {
                    PageLink(to = "motion") {"Motion & presence"}
                    PageLink(to = "theming") {"Theming"}
                    PageLink(to = "tools/theme-builder") {"Theme builder"}
                }
            }
        }
    }
}
