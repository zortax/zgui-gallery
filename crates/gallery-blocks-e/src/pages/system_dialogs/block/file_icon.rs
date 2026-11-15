use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::files::FileKind;

/// A file's icon on a small tile in its type's colour, as a file manager draws it.
#[component]
pub fn FileIcon(kind: FileKind, #[prop(default = IconSize::Sm)] size: IconSize) -> impl IntoView {
    view! {
        box(class = "sd-ficon", attr:data-tint = kind.tint()) {
            Lucide(icon = kind.icon(), size = size)
        }
    }
}
