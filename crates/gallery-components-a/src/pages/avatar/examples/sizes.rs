use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const THEO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/theo.png");

#[component]
pub fn AvatarSizes() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Avatar(size = AvatarSize::Sm, src = THEO, label = "Theo Laurent") {"TL"}
                Avatar(size = AvatarSize::Md, src = THEO, label = "Theo Laurent") {"TL"}
                Avatar(size = AvatarSize::Lg, src = THEO, label = "Theo Laurent") {"TL"}
            }
            row(class = "doc-row") {
                Avatar(size = AvatarSize::Sm, label = "Lucía Fernández") {"LF"}
                Avatar(size = AvatarSize::Md, label = "Lucía Fernández") {"LF"}
                Avatar(size = AvatarSize::Lg, label = "Lucía Fernández") {"LF"}
            }
        }
    }
}
