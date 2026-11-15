use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Activity, Extra};
use super::invite_answer::InviteAnswerProps;

/// What an entry shows under its sentence: a quote, a pull request, a deploy or the
/// buttons to answer an invitation.
#[component]
pub fn ActivityExtra(activity: Activity) -> impl IntoView {
    match activity.extra {
        Extra::None => AnyView::new(()),
        Extra::Quote(quote) => AnyView::new(view! {
            box(class = "activity-quote") { text {{quote}} }
        }),
        Extra::Pull { branch, merged } => AnyView::new(view! {
            row(class = "activity-pull") {
                Badge(
                    variant = if merged { BadgeVariant::Default } else { BadgeVariant::Outline },
                    class = "activity-pull__state",
                    attr:data-merged = merged.then(|| "true".to_owned())
                ) {
                    Lucide(icon = if merged { lucide::GIT_MERGE } else { lucide::GIT_PULL_REQUEST })
                    text {{if merged { "Merged" } else { "Open" }}}
                }
                row(class = "activity-pull__branch") {
                    Lucide(icon = lucide::GIT_BRANCH, size = IconSize::Sm)
                    text {{branch}}
                }
            }
        }),
        Extra::Deploy { target, took } => AnyView::new(view! {
            row(class = "activity-deploy") {
                box(class = "activity-deploy__dot")
                text {{format!("{target} · ready in {took}")}}
            }
        }),
        Extra::Invite => AnyView::new(view! { InviteAnswer(answer = activity.answer) }),
    }
}
