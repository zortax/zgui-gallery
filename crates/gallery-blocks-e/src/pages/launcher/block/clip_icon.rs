use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::clips::Clip;
use super::data::ClipKind;

/// A clip's mark in its row: the colour itself for a colour, a tiny picture for an image, and
/// the kind's icon otherwise.
#[component]
pub fn ClipIcon(clip: Clip) -> impl IntoView {
    match clip.kind {
        ClipKind::Color => AnyView::new(view! {
            box(class = "launcher-clip-icon launcher-clip-icon--color", style:background-color = clip.content.clone())
        }),
        ClipKind::Image => AnyView::new(view! {
            box(class = "launcher-clip-icon launcher-clip-icon--image")
        }),
        kind => AnyView::new(view! {
            box(class = "launcher-clip-icon") {
                Lucide(icon = kind.icon(), size = IconSize::Sm)
            }
        }),
    }
}
