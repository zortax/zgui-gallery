use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::Kind;

/// A kind's icon on a tinted square. The tint comes from the stylesheet, by kind.
#[component]
pub fn FileIcon(
    kind: Kind,
    #[prop(default = IconSize::Md)] size: IconSize,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    view! {
        box(class = "explorer-icon", class = class, attr:data-kind = kind.key()) {
            Lucide(icon = kind.icon(), size = size)
        }
    }
}
