use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SubtreeTokens() -> impl IntoView {
    install_stylesheet("example-theming-subtree", include_str!("subtree.css"));
    let round = RwSignal::new_local(false);

    view! {
        row(class = "subtree") {
            column(class = "subtree__panel") {
                text(class = "subtree__title") {"Workspace"}
                Button {
                    Lucide(icon = lucide::USER_PLUS)
                    "Invite people"
                }
            }
            // Custom properties inherit: re-pointing two tokens on a container re-themes every
            // component inside it, with no new rule and nothing rebuilt.
            column(
                class = "subtree__panel subtree__panel--danger",
                var:--zui-color-primary = "var(--zui-color-destructive)",
                var:--zui-color-ring = "var(--zui-color-destructive)",
                var:--zui-radius-md = move || round.get().then(|| "18px".to_owned())
            ) {
                text(class = "subtree__title") {"Danger zone"}
                Button {
                    Lucide(icon = lucide::TRASH_2)
                    "Delete workspace"
                }
                row(class = "subtree__switch") {
                    Switch(checked = round, a11y:label = "Rounder corners")
                    text {"Rounder corners"}
                }
            }
        }
    }
}
