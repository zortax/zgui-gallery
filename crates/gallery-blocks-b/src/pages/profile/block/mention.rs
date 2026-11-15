use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Person;
use super::person_preview::PersonPreviewProps;

/// An @mention in running text. Hovering or focusing it opens a preview of the person.
#[component]
pub fn Mention(team: RwSignal<Vec<Person>, LocalStorage>, handle: &'static str) -> impl IntoView {
    let person = team.with_untracked(|team| team.iter().find(|p| p.handle == handle).cloned());
    let Some(person) = person else {
        return AnyView::new(view! { text {{format!("@{handle}")}} });
    };
    let preview = StoredValue::new_local(person);

    AnyView::new(view! {
        HoverCard {
            HoverCardTrigger(class = "profile-mention", a11y:label = format!("@{handle}")) {
                text {{format!("@{handle}")}}
            }
            HoverCardContent(class = "profile-preview") {
                PersonPreview(person = preview.get_value())
            }
        }
    })
}
