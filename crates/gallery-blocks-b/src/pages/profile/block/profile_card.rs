use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Person;
use super::follow_button::FollowButtonProps;
use super::mention::MentionProps;
use super::person_avatar::PersonAvatarProps;
use super::profile_stats::ProfileStatsProps;

/// The profile of the team's owner: a cover, the avatar over its edge, the bio with
/// mentions that preview on hover, and the numbers.
#[component]
pub fn ProfileCard(team: RwSignal<Vec<Person>, LocalStorage>) -> impl IntoView {
    let owner = team.with_untracked(|team| team[0].clone());
    let handle = format!("@{} · {} at Acme Studio", owner.handle, owner.title);
    let following = RwSignal::new_local(false);
    let followers = Signal::derive_local(move || owner.followers + u32::from(following.get()));

    view! {
        column(class = "profile-card") {
            // The art is clipped to the cover; the avatar is not, so it can hang over the edge.
            box(class = "profile-card__cover") {
                box(class = "profile-card__art") {
                    box(class = "profile-card__shape profile-card__shape--1")
                    box(class = "profile-card__shape profile-card__shape--2")
                }
                box(class = "profile-card__avatar") {
                    PersonAvatar(person = owner.clone(), size = AvatarSize::Lg)
                }
            }
            column(class = "profile-card__body") {
                row(class = "profile-card__top") {
                    spacer()
                    row(class = "profile-card__actions") {
                        Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                            Lucide(icon = lucide::MAIL)
                            "Message"
                        }
                        FollowButton(following = following)
                        DropdownMenu {
                            DropdownMenuTrigger(
                                variant = ButtonVariant::Outline,
                                size = ButtonSize::IconSm,
                                a11y:label = "More"
                            ) {
                                Lucide(icon = lucide::ELLIPSIS)
                            }
                            DropdownMenuContent {
                                MenuItem {
                                    Lucide(icon = lucide::LINK)
                                    "Copy profile link"
                                }
                                MenuItem {
                                    Lucide(icon = lucide::SHARE_2)
                                    "Share profile"
                                }
                                MenuSeparator()
                                MenuItem(destructive = true) {
                                    Lucide(icon = lucide::FLAG)
                                    "Report"
                                }
                            }
                        }
                    }
                }
                column(class = "profile-card__who") {
                    row(class = "profile-card__name") {
                        text {{owner.name.clone()}}
                        Lucide(
                            icon = lucide::BADGE_CHECK,
                            class = "profile-card__verified",
                            label = "Verified"
                        )
                    }
                    text(class = "profile-card__handle") {{handle}}
                }
                box(class = "profile-card__bio") {
                    text {"Designing calm software at Acme Studio with "}
                    Mention(team = team, handle = "jonas")
                    text {" and "}
                    Mention(team = team, handle = "aiko")
                    text {". Previously at Northwind. Writes about design systems, type and tools."}
                }
                row(class = "profile-card__meta") {
                    row(class = "profile-card__fact") {
                        Lucide(icon = lucide::MAP_PIN, size = IconSize::Sm)
                        text {"Lisbon, Portugal"}
                    }
                    row(class = "profile-card__fact") {
                        Lucide(icon = lucide::LINK, size = IconSize::Sm)
                        text(class = "profile-card__link") {"maya.design"}
                    }
                    row(class = "profile-card__fact") {
                        Lucide(icon = lucide::CALENDAR, size = IconSize::Sm)
                        text {"Joined March 2021"}
                    }
                }
                ProfileStats(followers = followers)
            }
        }
    }
}
