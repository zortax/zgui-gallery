use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("item.css");

#[component]
pub fn ItemSettings() -> impl IntoView {
    install_stylesheet("example-item", CSS);
    let two_factor = RwSignal::new_local(true);
    let digest = RwSignal::new_local(false);
    let two_factor_label = NodeRef::new();
    let digest_label = NodeRef::new();

    view! {
        ItemGroup(class = "item-panel", a11y:label = "Account settings") {
            Item {
                ItemMedia(variant = ItemMediaVariant::Icon) {
                    Lucide(icon = lucide::SHIELD_CHECK)
                }
                ItemContent {
                    ItemTitle { text(node_ref = two_factor_label) {"Two-factor authentication"} }
                    ItemDescription {"Ask for a code from your authenticator app at sign-in."}
                }
                ItemActions {
                    Switch(checked = two_factor, labelled_by = two_factor_label)
                }
            }
            ItemSeparator()
            Item {
                ItemMedia(variant = ItemMediaVariant::Icon) {
                    Lucide(icon = lucide::MAIL)
                }
                ItemContent {
                    ItemTitle { text(node_ref = digest_label) {"Weekly digest"} }
                    ItemDescription {"A summary of activity in your projects, every Monday."}
                }
                ItemActions {
                    Switch(checked = digest, labelled_by = digest_label)
                }
            }
            ItemSeparator()
            Item {
                ItemMedia(variant = ItemMediaVariant::Icon) {
                    Lucide(icon = lucide::KEY_ROUND)
                }
                ItemContent {
                    ItemTitle {"Personal access tokens"}
                    ItemDescription {"3 active tokens · last used yesterday"}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Manage"}
                }
            }
            ItemSeparator()
            Item {
                ItemMedia(variant = ItemMediaVariant::Icon) {
                    Lucide(icon = lucide::TRASH_2)
                }
                ItemContent {
                    ItemTitle {"Delete account"}
                    ItemDescription {"Remove your account and every project you own."}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Destructive, size = ButtonSize::Sm) {"Delete"}
                }
            }
        }
    }
}
