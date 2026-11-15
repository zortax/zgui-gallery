use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::AUTHORS;

/// An author's initials in a circle of their own colour.
#[component]
pub fn AuthorAvatar(author: u8) -> impl IntoView {
    let who = &AUTHORS[usize::from(author)];
    view! {
        Avatar(size = AvatarSize::Sm, label = who.name, class = "gitc-avatar", attr:data-author = author.to_string()) {
            AvatarFallback {{who.initials}}
        }
    }
}
