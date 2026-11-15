use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::board::Board;
use super::data::{Person, Stage, TEAM};
use super::person_avatar::PersonAvatarProps;

/// The board's title, its people, a search over every card and a button for a new one.
#[component]
pub fn BoardHeader(board: Board) -> impl IntoView {
    let total = move || board.tasks.with(Vec::len);
    let done = move || {
        board
            .tasks
            .with(|t| t.iter().filter(|t| t.stage == Stage::Done).count())
    };

    view! {
        row(class = "kanban-header") {
            column(class = "kanban-header__title") {
                row(class = "kanban-header__name") {
                    text {"Website relaunch"}
                    Badge(variant = BadgeVariant::Outline) {"Sprint 14"}
                }
                text(class = "kanban-header__meta") {
                    {move || format!("Oct 13 – Oct 24 · {} of {} done", done(), total())}
                }
            }
            spacer()
            AvatarGroup(size = AvatarSize::Sm, class = "kanban-header__team") {
                for person in move || TEAM, key = |p: &Person| p.initials {
                    PersonAvatar(person = person)
                }
            }
            InputGroup(class = "kanban-header__search") {
                InputGroupAddon { Lucide(icon = lucide::SEARCH) }
                InputGroupInput(
                    value = board.query,
                    placeholder = "Filter cards",
                    a11y:label = "Filter cards"
                )
            }
            Button(size = ButtonSize::Sm, on:click = move |_| board.adding.set(Some(Stage::Todo))) {
                Lucide(icon = lucide::PLUS)
                "New card"
            }
        }
    }
}
