use zgui::prelude::*;
use zgui::{component, view};

use super::data;
use super::profile_card::ProfileCardProps;
use super::team_section::TeamSectionProps;

/// A profile with its cover, stats and follow button, and the team it belongs to.
///
/// The block keeps the size of its frame; the profile and the team scroll inside it, in a
/// region that keeps its scrollbar, so an invite that adds a card never changes its width.
#[component]
pub fn Profile() -> impl IntoView {
    install_stylesheet("block-profile", include_str!("block.css"));
    let team = RwSignal::new_local(data::team());

    view! {
        column(class = "profile") {
            column(class = "profile__scroll") {
                ProfileCard(team = team)
                TeamSection(team = team)
            }
        }
    }
}
