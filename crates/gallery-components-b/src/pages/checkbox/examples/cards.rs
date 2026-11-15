use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("cards.css");

#[component]
pub fn CheckboxCards() -> impl IntoView {
    install_stylesheet("example-checkbox-cards", CSS);

    view! {
        column(class = "scopes") {
            text(class = "scopes__title") {"Token permissions"}
            ScopeCard(
                icon = lucide::FOLDER_GIT_2,
                title = "Repositories",
                detail = "Read and write code, issues and pull requests.",
                on = true
            )
            ScopeCard(
                icon = lucide::PACKAGE,
                title = "Packages",
                detail = "Publish and delete packages in the registry.",
                on = false
            )
            ScopeCard(
                icon = lucide::SHIELD_CHECK,
                title = "Admin",
                detail = "Manage members, billing and security settings.",
                on = false
            )
        }
    }
}

/// A checkbox drawn as a card. Pressing anywhere on the card toggles it.
#[component]
fn ScopeCard(
    icon: &'static str,
    title: &'static str,
    detail: &'static str,
    on: bool,
) -> impl IntoView {
    let checked = RwSignal::new_local(Checked::from(on));
    // The box only shows the state. Its presses bubble up to the card, which toggles once.
    let shown = Binding::controlled(checked, |_: Checked| {});
    view! {
        row(
            class = "scope",
            attr:data-checked = move || checked.get().is_checked().then(|| "true".to_owned()),
            on:click = move |_| checked.update(|c| *c = c.toggled())
        ) {
            Lucide(icon = icon, class = "scope__icon")
            column(class = "scope__text") {
                text(class = "scope__title") {{title}}
                text(class = "scope__detail") {{detail}}
            }
            Checkbox(checked = shown, a11y:label = title)
        }
    }
}
