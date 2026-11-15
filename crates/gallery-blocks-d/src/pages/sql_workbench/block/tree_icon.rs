use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::catalog::Key;
use super::schema::Kind;

/// The icon of a node, coloured by what it is: a key for a primary-key column, a link for a
/// foreign key.
#[component]
pub fn TreeIcon(kind: Kind) -> impl IntoView {
    let (icon, tone) = match kind {
        Kind::Database => (lucide::DATABASE, "database"),
        Kind::Schema => (lucide::LAYERS, "schema"),
        Kind::Folder => (lucide::FOLDER, "folder"),
        Kind::Table => (lucide::TABLE_2, "table"),
        Kind::View => (lucide::EYE, "view"),
        Kind::Column(Key::Primary) => (lucide::KEY_ROUND, "pk"),
        Kind::Column(Key::Foreign(_)) => (lucide::LINK_2, "fk"),
        Kind::Column(Key::None) => (lucide::COLUMNS_3, "column"),
        Kind::Function => (lucide::SQUARE_FUNCTION, "function"),
        Kind::Index { unique: true } => (lucide::HASH, "unique"),
        Kind::Index { unique: false } => (lucide::LIST_ORDERED, "index"),
    };

    view! {
        box(class = "sqlw-node__icon", attr:data-tone = tone) {
            Lucide(icon = icon, size = IconSize::Sm)
        }
    }
}
