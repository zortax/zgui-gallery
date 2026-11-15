use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::conversation_row::ConversationRowProps;
use super::data::Conversation;

/// The left pane: a heading, a search field and every conversation that matches it.
#[component]
pub fn ConversationList(
    conversations: Vec<Conversation>,
    active: RwSignal<u32, LocalStorage>,
) -> impl IntoView {
    let query = RwSignal::new_local(String::new());
    let all = StoredValue::new_local(conversations);
    let shown = move || -> Vec<Conversation> {
        let needle = query.get().trim().to_lowercase();
        all.with_value(|all| {
            all.iter()
                .filter(|c| needle.is_empty() || c.contact.name.to_lowercase().contains(&needle))
                .cloned()
                .collect()
        })
    };
    let unread = move || all.with_value(|all| all.iter().map(|c| c.unread.get()).sum::<u32>());

    view! {
        column(class = "chat-list") {
            row(class = "chat-list__header") {
                text(class = "chat-list__title") {"Messages"}
                Badge(
                    variant = BadgeVariant::Secondary,
                    class = "chat-list__count",
                    attr:data-none = move || (unread() == 0).then(|| "true".to_owned())
                ) {
                    {move || unread().to_string()}
                }
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "New message"
                ) {
                    Lucide(icon = lucide::SQUARE_PEN)
                }
            }
            InputGroup(class = "chat-list__search") {
                InputGroupAddon { Lucide(icon = lucide::SEARCH) }
                InputGroupInput(value = query, placeholder = "Search people", a11y:label = "Search")
            }
            ScrollArea(class = "chat-list__scroll", label = "Conversations") {
                column(class = "chat-list__items") {
                    for conversation in move || shown(), key = |c: &Conversation| c.id {
                        ConversationRow(conversation = conversation, active = active)
                    }
                    if move || shown().is_empty() {
                        text(class = "chat-list__none") {"Nobody by that name."}
                    } else {}
                }
            }
        }
    }
}
