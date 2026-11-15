use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::design_panel::DesignPanelProps;
use super::page_panel::PagePanelProps;
use super::studio::Studio;

/// The right-hand panel. Its heading names what is selected; under it the page panel and the
/// design panel share one grid cell and cross-fade, so selecting something never moves the
/// panel or anything beside it.
#[component]
pub fn Inspector(studio: Studio) -> impl IntoView {
    let picked = move || !studio.selection.with(Vec::is_empty);
    let active = move |on: bool| move || (picked() == on).then(|| "true".to_owned());
    let icon = Signal::derive_local(move || match studio.single() {
        Some(shape) => shape.kind.icon(),
        None if picked() => lucide::LAYERS,
        None => lucide::FILE,
    });
    let title = move || match studio.selection.with(Vec::len) {
        0 => "Page".to_owned(),
        1 => studio.single().map(|s| s.name).unwrap_or_default(),
        n => format!("{n} layers"),
    };
    let meta = move || match studio.single() {
        Some(shape) => shape.kind.label().to_owned(),
        None if picked() => "Mixed".to_owned(),
        None => super::data::PAGE.to_owned(),
    };

    view! {
        column(class = "vc-inspector") {
            row(class = "vc-inspector__head") {
                box(class = "vc-inspector__icon") {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
                text(class = "vc-inspector__title") {{move || title()}}
                text(class = "vc-inspector__meta") {{move || meta()}}
            }
            stack(class = "vc-inspector__body") {
                box(class = "vc-inspector__pane", attr:data-active = active(false)) {
                    PagePanel(studio = studio)
                }
                box(class = "vc-inspector__pane", attr:data-active = active(true)) {
                    DesignPanel(studio = studio)
                }
            }
        }
    }
}
