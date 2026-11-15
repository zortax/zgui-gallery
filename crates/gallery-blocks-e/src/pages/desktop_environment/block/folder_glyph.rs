use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

/// A folder drawn from boxes: the back with its tab, and the front with an emblem on it. It
/// takes the accent colour, so a new accent repaints every folder.
#[component]
pub fn FolderGlyph(
    #[prop(optional)] emblem: Option<&'static str>,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let emblem = emblem.map(|icon| {
        view! {
            box(class = "de-folder__emblem") { Lucide(icon = icon, size = IconSize::Sm) }
        }
        .into_view()
    });

    view! {
        box(class = "de-folder", class = class, a11y:hidden = true) {
            box(class = "de-folder__tab")
            box(class = "de-folder__back")
            box(class = "de-folder__front") {{emblem}}
        }
    }
}
