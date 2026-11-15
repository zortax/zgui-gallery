use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::VOLUMES;
use super::tree::Id;
use super::usage::Usage;

/// One folder of the path: a link back up to it, or the folder shown.
#[component]
pub fn Crumb(usage: Usage, id: Id, last: Signal<bool, LocalStorage>) -> impl IntoView {
    let name = move || usage.name(id);
    let icon = (id == 0).then(|| {
        view! { Lucide(icon = VOLUMES[usage.volume.get_untracked()].icon, size = IconSize::Sm) }
            .into_view()
    });
    let separator = (id != 0).then(|| {
        view! {
            BreadcrumbSeparator(class = "dusage-crumb__sep") {
                Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
            }
        }
        .into_view()
    });

    view! {
        {separator}
        BreadcrumbItem(class = "dusage-crumb", attr:data-root = (id == 0).then(|| "true".to_owned())) {
            {icon}
            if move || last.get() {
                BreadcrumbPage(class = "dusage-crumb__page") {
                    text(class = "dusage-crumb__name") {{move || name()}}
                }
            } else {
                BreadcrumbLink(class = "dusage-crumb__link", on:click = move |_| usage.open(id)) {
                    text(class = "dusage-crumb__name") {{move || name()}}
                }
            }
        }
    }
}
