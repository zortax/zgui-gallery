use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::crumb::CrumbProps;
use super::tree::Id;
use super::usage::Usage;

/// The path of the folder shown, one link per folder above it. The bar has a fixed height and
/// never wraps: a long path narrows its middle entries, which ellipsize.
#[component]
pub fn Crumbs(usage: Usage) -> impl IntoView {
    // Keyed by volume as well as by folder: the same index names another folder on another
    // volume.
    let trail = Memo::new(move |_| {
        let (volume, folder) = (usage.volume.get(), usage.folder.get());
        let trail = usage.tree().trail(folder);
        trail.into_iter().map(|id| (volume, id)).collect::<Vec<_>>()
    });

    view! {
        Breadcrumb(class = "dusage-crumbs") {
            BreadcrumbList(class = "dusage-crumbs__list") {
                for step in move || trail.get(), key = |step: &(usize, Id)| *step {
                    Crumb(
                        usage = usage,
                        id = step.1,
                        last = Signal::derive_local(move || trail.with(|t| t.last() == Some(&step)))
                    )
                }
            }
        }
    }
}
