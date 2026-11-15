//! Every colour token as a live swatch.

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_tokens::{ColorTokens, ControlTokens, ScaleTokens};

use super::active::TokenMetaProps;

/// A colour group: its heading, its description, and which token names (after `--zui-color-`)
/// it holds.
type Group = (&'static str, &'static str, fn(&str) -> bool);

/// The colour groups.
const GROUPS: &[Group] = &[
    (
        "Surfaces and text",
        "The page, raised surfaces, the brand tint and the text on each.",
        |n| !is_status(n) && !is_line(n) && !n.starts_with("chart-") && !n.starts_with("sidebar"),
    ),
    (
        "Status",
        "Tones for messages and outcomes, each with a foreground.",
        is_status,
    ),
    (
        "Lines and focus",
        "Hairlines, field borders, the focus ring and the scrim.",
        is_line,
    ),
    (
        "Charts",
        "Five series colours, the same in both schemes.",
        |n| n.starts_with("chart-"),
    ),
    ("Sidebar", "The sidebar's own palette.", |n| {
        n.starts_with("sidebar")
    }),
];

fn is_status(name: &str) -> bool {
    ["destructive", "danger", "success", "warning", "info"]
        .iter()
        .any(|tone| name.starts_with(tone))
}

fn is_line(name: &str) -> bool {
    matches!(name, "border" | "input" | "ring" | "scrim")
}

/// The semantic colours, grouped.
#[component]
pub(crate) fn ColorGroups() -> impl IntoView {
    view! {
        column(class = "tok-groups") {
            {GROUPS
                .iter()
                .map(|(title, description, keep)| {
                    let names: Vec<&'static str> = ColorTokens::PROPERTIES
                        .iter()
                        .copied()
                        .filter(|name| keep(name.trim_start_matches("--zui-color-")))
                        .collect();
                    view! {
                        SubSection(title = *title, description = *description) {
                            SwatchGrid(names = names)
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
            SubSection(
                title = "Control colours",
                description = "Control tokens that point to different colour tokens in light and \
                               dark."
            ) {
                SwatchGrid(names = ControlTokens::PROPERTIES.to_vec())
            }
        }
    }
}

/// A grid of swatches.
#[component]
fn SwatchGrid(names: Vec<&'static str>) -> impl IntoView {
    view! {
        box(class = "tok-swatches") {
            {names
                .into_iter()
                .map(|name| view! { ColorSwatch(name = name) }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

/// One colour token: the colour over a light and a dark half, so transparency shows.
#[component]
fn ColorSwatch(name: &'static str) -> impl IntoView {
    view! {
        column(class = "tok-swatch") {
            box(class = "tok-swatch__chip") {
                box(class = "tok-swatch__under") {
                    box(
                        class = "tok-swatch__fill",
                        style:background-color = Some(format!("var({name})"))
                    )
                }
            }
            TokenMeta(name = name)
        }
    }
}

/// The two twelve-step ramps.
#[component]
pub(crate) fn Ramps() -> impl IntoView {
    let (neutral, accent): (Vec<&'static str>, Vec<&'static str>) = ScaleTokens::PROPERTIES
        .iter()
        .partition(|name| name.contains("neutral"));

    view! {
        column(class = "tok-ramps") {
            Ramp(title = "neutral", names = neutral)
            Ramp(title = "accent", names = accent)
            row(class = "tok-ramp__legend") {
                {RAMP_USES
                    .iter()
                    .map(|(steps, usage)| view! {
                        column(class = "tok-ramp__use") {
                            text(class = "tok-ramp__steps") {{*steps}}
                            text {{*usage}}
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}

const RAMP_USES: &[(&str, &str)] = &[
    ("1–2", "backgrounds"),
    ("3–5", "component fills"),
    ("6–8", "borders"),
    ("9–10", "solid fills"),
    ("11–12", "text"),
];

/// One ramp: twelve chips in a row, each copying its own variable.
#[component]
fn Ramp(title: &'static str, names: Vec<&'static str>) -> impl IntoView {
    view! {
        row(class = "tok-ramp") {
            text(class = "tok-ramp__title") {{title}}
            row(class = "tok-ramp__steps-row") {
                {names
                    .into_iter()
                    .enumerate()
                    .map(|(index, name)| view! {
                        column(class = "tok-ramp__step") {
                            box(
                                class = "tok-ramp__chip",
                                style:background-color = Some(format!("var({name})"))
                            )
                            row(class = "tok-ramp__foot") {
                                text(class = "tok-ramp__index") {{(index + 1).to_string()}}
                                CopyButton(
                                    text = Signal::stored_local(format!("var({name})")),
                                    label = format!("Copy var({name})"),
                                    size = zgui_ui::prelude::ButtonSize::IconXs
                                )
                            }
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}
