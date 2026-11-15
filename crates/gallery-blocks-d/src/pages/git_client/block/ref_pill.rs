use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::history::RefLabel;

/// A branch or tag name in front of a commit's subject, in its lane's colour.
///
/// The checked-out branch is filled; a branch whose upstream points at the same commit carries
/// a small cloud instead of a second pill.
#[component]
pub fn RefPill(label: RefLabel, color: u8) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let (kind, icon, name, head, synced) = match label {
        RefLabel::Local { name, head, synced } => ("local", lucide::GIT_BRANCH, name, head, synced),
        RefLabel::Remote(name) => ("remote", lucide::CLOUD, name, false, false),
        RefLabel::Tag(name) => ("tag", lucide::TAG, name, false, false),
    };

    view! {
        row(
            class = "gitc-pill",
            attr:data-kind = kind,
            attr:data-color = color.to_string(),
            attr:data-head = on(head)
        ) {
            Lucide(icon = if head { lucide::CHECK } else { icon }, size = IconSize::Sm)
            text(class = "gitc-pill__name") {{name}}
            {synced.then(|| view! { Lucide(icon = lucide::CLOUD, size = IconSize::Sm, class = "gitc-pill__synced") }.into_view())}
        }
    }
}
