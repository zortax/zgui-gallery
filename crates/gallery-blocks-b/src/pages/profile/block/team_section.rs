use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Person;
use super::invite_card::InviteCardProps;
use super::member_card::MemberCardProps;

/// The team as a grid of cards, with a card at the end to invite someone.
#[component]
pub fn TeamSection(team: RwSignal<Vec<Person>, LocalStorage>) -> impl IntoView {
    let online = move || {
        team.with(|team| {
            team.iter()
                .filter(|p| p.status == super::data::Status::Online)
                .count()
        })
    };
    let count = move || team.with(Vec::len);

    view! {
        column(class = "profile-team") {
            row(class = "profile-team__head") {
                text(class = "profile-team__title") {"Acme Studio team"}
                Badge(variant = BadgeVariant::Secondary, class = "profile-team__count") {
                    {move || format!("{} people", count())}
                }
                spacer()
                row(class = "profile-team__online") {
                    box(class = "profile-team__dot")
                    text(class = "profile-team__online-count") {
                        {move || format!("{} online now", online())}
                    }
                }
            }
            box(class = "profile-team__grid") {
                for person in move || team.get(), key = |p: &Person| (p.id, p.pending) {
                    MemberCard(person = person)
                }
                InviteCard(team = team)
            }
        }
    }
}
