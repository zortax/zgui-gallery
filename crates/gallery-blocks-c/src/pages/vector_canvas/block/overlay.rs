use zgui::prelude::*;
use zgui::{component, view};

use super::frame_labels::FrameLabelsProps;
use super::guides::GuidesProps;
use super::hover_outline::HoverOutlineProps;
use super::marquee::MarqueeProps;
use super::pen_preview::PenPreviewProps;
use super::picked_outlines::PickedOutlinesProps;
use super::selection_box::SelectionBoxProps;
use super::studio::Studio;

/// Everything drawn over the page in screen pixels rather than world units: frame names,
/// outlines, the selection's handles, smart guides, the rubber band and the pen's line. Being
/// outside the world layer, none of it grows or shrinks with the zoom. The layer itself takes
/// no presses; only the handles and labels in it do.
#[component]
pub fn Overlay(studio: Studio, stage: NodeRef) -> impl IntoView {
    view! {
        box(class = "vc-overlay") {
            FrameLabels(studio = studio)
            HoverOutline(studio = studio)
            PickedOutlines(studio = studio)
            SelectionBox(studio = studio, stage = stage)
            Guides(studio = studio)
            Marquee(studio = studio)
            PenPreview(studio = studio)
        }
    }
}
