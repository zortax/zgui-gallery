use zgui::prelude::*;
use zgui::{component, view};

use super::data::RECENT_SLOTS;
use super::lab::Lab;
use super::paint::Paint;
use super::recent_chip::RecentChipProps;

/// The colours picked most recently, newest first. Every slot is always drawn, and the slots
/// are what size the strip, so it is the same size when it is empty. The chips float over
/// the slots, placed by a transform from their index, so a newly recorded colour pushes the
/// others along and they slide there.
#[component]
pub fn RecentStrip(lab: Lab) -> impl IntoView {
    let slots = (0..RECENT_SLOTS)
        .map(|_| view! { box(class = "lab-recent__slot") }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "lab-recent") {
            row(class = "lab-recent__head") {
                text(class = "lab-pane-head__title") {"Recent"}
                text(class = "lab-pane-head__meta") {
                    {move || format!("{:02} of {RECENT_SLOTS}", lab.recent.with(Vec::len))}
                }
            }
            box(class = "lab-recent__grid") {
                {slots}
                for paint in move || lab.recent.get(), key = |paint: &Paint| paint.to_hex() {
                    RecentChip(lab = lab, paint = paint)
                }
            }
        }
    }
}
