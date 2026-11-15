use zgui::prelude::*;
use zgui::{component, view};

use super::data::FieldKind;
use super::field_row::FieldRowProps;
use super::item_title::ItemTitleProps;
use super::notes_field::NotesFieldProps;
use super::password_field::PasswordFieldProps;
use super::totp_field::TotpFieldProps;
use super::vault::Vault;

/// One item: its title, its fields, its notes and tags, and when it last changed.
#[component]
pub fn ItemBody(vault: Vault, index: usize) -> impl IntoView {
    let spec = vault.with_item(index, |item| item.spec());
    let fields = spec
        .fields
        .iter()
        .enumerate()
        .map(|(field, f)| match f.kind {
            FieldKind::Password => {
                AnyView::new(view! { PasswordField(vault = vault, index = index, field = field) })
            }
            FieldKind::Totp => {
                AnyView::new(view! { TotpField(vault = vault, index = index, field = field) })
            }
            _ => AnyView::new(view! { FieldRow(vault = vault, index = index, field = field) }),
        })
        .collect::<Vec<_>>();
    let history = move || {
        vault.with_item(index, |item| {
            let changed = item
                .password()
                .map(|_| format!(" · Password changed {}", item.changed))
                .unwrap_or_default();
            format!(
                "Modified {} · Created {}{changed}",
                item.modified, spec.created
            )
        })
    };

    view! {
        column(class = "vault-item") {
            ItemTitle(vault = vault, index = index)
            column(class = "vault-card", a11y:role = {Role::Group}, a11y:label = "Fields") {
                {fields}
            }
            NotesField(vault = vault, index = index)
            row(class = "vault-item__tags") {
                {spec.tags.iter().map(|tag| view! {
                    text(class = "vault-tag") {{format!("#{tag}")}}
                }.into_view()).collect::<Vec<_>>()}
            }
            text(class = "vault-item__history") {{move || history()}}
        }
    }
}
