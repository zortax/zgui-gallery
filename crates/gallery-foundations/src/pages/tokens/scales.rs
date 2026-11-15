//! The non-colour token groups, each drawn with what it controls.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_tokens::{MotionTokens, RadiusTokens, ShadowTokens, SpacingTokens, TypeTokens};

use super::active::TokenMetaProps;

/// `var(--name)`.
fn var(name: &str) -> String {
    format!("var({name})")
}

/// The names of `group` that contain `part`.
fn named(group: &'static [&'static str], part: &str) -> Vec<&'static str> {
    group
        .iter()
        .copied()
        .filter(|name| name.contains(part))
        .collect()
}

/// One bar per spacing step, as wide as the step.
#[component]
pub(crate) fn SpacingScale() -> impl IntoView {
    view! {
        column(class = "tok-rows") {
            {SpacingTokens::PROPERTIES
                .iter()
                .map(|name| view! {
                    row(class = "tok-row") {
                        box(class = "tok-row__visual") {
                            box(class = "tok-space", style:width = Some(var(name)))
                        }
                        TokenMeta(name = name)
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

/// One box per radius step.
#[component]
pub(crate) fn RadiusScale() -> impl IntoView {
    view! {
        box(class = "tok-tiles") {
            {RadiusTokens::PROPERTIES
                .iter()
                .map(|name| view! {
                    column(class = "tok-tile") {
                        box(class = "tok-tile__stage") {
                            box(class = "tok-radius", style:border-radius = Some(var(name)))
                        }
                        TokenMeta(name = name)
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

/// One card per shadow step.
#[component]
pub(crate) fn ShadowScale() -> impl IntoView {
    view! {
        box(class = "tok-tiles") {
            {ShadowTokens::PROPERTIES
                .iter()
                .map(|name| view! {
                    column(class = "tok-tile") {
                        box(class = "tok-tile__stage tok-tile__stage--plain") {
                            box(class = "tok-shadow", style:box-shadow = Some(var(name)))
                        }
                        TokenMeta(name = name)
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

/// Every size with its paired line height, then the weights, the tracking and the families.
#[component]
pub(crate) fn TypeScale() -> impl IntoView {
    let sizes = named(TypeTokens::PROPERTIES, "-size-");
    let weights = named(TypeTokens::PROPERTIES, "-weight-");
    let tracking = named(TypeTokens::PROPERTIES, "-tracking-");
    let families = named(TypeTokens::PROPERTIES, "-family-");

    view! {
        column(class = "tok-type") {
            column(class = "tok-rows") {
                {sizes
                    .into_iter()
                    .map(|name| {
                        let leading = name.replace("-size-", "-leading-");
                        view! {
                            row(class = "tok-row tok-row--type") {
                                text(
                                    class = "tok-type__sample",
                                    style:font-size = Some(var(name)),
                                    style:line-height = Some(format!("var({leading})"))
                                ) {"The quick brown fox"}
                                TokenMeta(name = name)
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            box(class = "tok-tiles tok-tiles--wide") {
                {weights
                    .into_iter()
                    .chain(tracking)
                    .chain(families)
                    .map(|name| {
                        let property = if name.contains("-weight-") {
                            "font-weight"
                        } else if name.contains("-tracking-") {
                            "letter-spacing"
                        } else {
                            "font-family"
                        };
                        let declaration = Some(format!("{property}: {}", var(name)));
                        view! {
                            column(class = "tok-tile") {
                                box(class = "tok-tile__stage tok-tile__stage--text") {
                                    text(class = "tok-type__word", style = declaration) {
                                        "Typeset"
                                    }
                                }
                                TokenMeta(name = name)
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
        }
    }
}

/// Durations and easings: hover a row and its dot crosses the track with that token.
#[component]
pub(crate) fn MotionScale() -> impl IntoView {
    let durations = named(MotionTokens::PROPERTIES, "-duration-");
    let easings = named(MotionTokens::PROPERTIES, "-ease-");

    view! {
        column(class = "tok-rows") {
            {durations
                .into_iter()
                .map(|name| view! {
                    MotionRow(name = name, duration = var(name), ease = EASE)
                }.into_view())
                .chain(easings.into_iter().map(|name| view! {
                    MotionRow(name = name, duration = SLOW.to_owned(), ease = var(name))
                }.into_view()))
                .collect::<Vec<_>>()}
        }
    }
}

/// The curve the duration rows share.
const EASE: &str = "var(--zui-motion-ease-standard)";
/// The duration the easing rows share, long enough to see a curve.
const SLOW: &str = "900ms";

/// One motion token on a track.
#[component]
fn MotionRow(
    name: &'static str,
    #[prop(into)] duration: String,
    #[prop(into)] ease: String,
) -> impl IntoView {
    view! {
        row(
            class = "tok-row tok-row--motion",
            var:--tok-duration = Some(duration),
            var:--tok-ease = Some(ease)
        ) {
            box(class = "tok-row__visual") {
                box(class = "tok-track") {
                    box(class = "tok-track__dot")
                }
            }
            TokenMeta(name = name)
        }
    }
}
