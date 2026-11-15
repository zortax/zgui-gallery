use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{ACTIVITY, Activity};

/// What the team did recently, newest first.
#[component]
pub fn TeamActivity() -> impl IntoView {
    view! {
        Card(class = "dash-activity") {
            CardHeader {
                CardTitle {"Team activity"}
                CardDescription {"Across sales, support and marketing."}
                CardAction {
                    Button(variant = ButtonVariant::Ghost, size = ButtonSize::Xs) {"View all"}
                }
            }
            CardContent {
                column(class = "dash-activity__list") {
                    {ACTIVITY
                        .iter()
                        .map(|entry| view! { ActivityRow(entry = entry) }.into_view())
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}

#[component]
fn ActivityRow(entry: &'static Activity) -> impl IntoView {
    view! {
        row(class = "dash-activity__row") {
            Avatar(size = AvatarSize::Sm, label = entry.name) {
                AvatarFallback {{entry.initials}}
            }
            box(class = "dash-activity__text") {
                text(class = "dash-activity__name") {{entry.name}}
                text {{format!(" {} ", entry.action)}}
                text(class = "dash-activity__detail") {{entry.detail}}
            }
            text(class = "dash-activity__when") {{entry.when}}
        }
    }
}
