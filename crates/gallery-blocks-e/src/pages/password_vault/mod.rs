//! The Password Vault block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::password_vault::PasswordVaultProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/password_vault.rs",
    "block/vault.rs",
    "block/editing.rs",
    "block/secrets.rs",
    "block/locking.rs",
    "block/item.rs",
    "block/generator.rs",
    "block/strength.rs",
    "block/totp.rs",
    "block/audit.rs",
    "block/header_bar.rs",
    "block/sidebar.rs",
    "block/nav_item.rs",
    "block/item_list.rs",
    "block/item_row.rs",
    "block/item_menu.rs",
    "block/letter_tile.rs",
    "block/item_detail.rs",
    "block/detail_toolbar.rs",
    "block/edit_actions.rs",
    "block/item_body.rs",
    "block/item_title.rs",
    "block/field_row.rs",
    "block/password_field.rs",
    "block/totp_field.rs",
    "block/secret_value.rs",
    "block/password_text.rs",
    "block/strength_meter.rs",
    "block/countdown_ring.rs",
    "block/copy_button.rs",
    "block/reveal_button.rs",
    "block/notes_field.rs",
    "block/generator_popover.rs",
    "block/generator_panel.rs",
    "block/generator_options.rs",
    "block/option_switch.rs",
    "block/watchtower_view.rs",
    "block/risk_tile.rs",
    "block/report_row.rs",
    "block/status_bar.rs",
    "block/clipboard_status.rs",
    "block/lock_screen.rs",
    "block/data.rs",
    "block/words.txt",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Password Vault",
            lead = "Vaults and categories, a searchable item list, editable fields, one-time \
                    codes, a password generator, Watchtower and a lock screen.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                PasswordVault()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "textarea") {"Textarea"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "kbd") {"Kbd"}
                }
                Prose(text = "One-time codes are RFC 6238 TOTP. The countdown ring is a \
                    `conic-gradient` animated in CSS through a registered `@property`.")
            }
        }
    }
}
