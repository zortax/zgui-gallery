use zgui::prelude::*;
use zgui::{component, view};

use super::data::TEMPLATE;
use super::doc::HexDoc;
use super::structure_chunk::StructureChunkProps;
use super::structure_field::StructureFieldProps;

/// The PNG template as a tree: the signature, then every chunk with its fields. Pressing an
/// entry selects its bytes.
///
/// Chunks unfold with `Collapsible`, which animates the height it measures. The list's length
/// changes as they do, so the scroll region keeps its scrollbar gutter at all times
/// (`overflow-y: scroll`) and the names never shift sideways when it starts to overflow.
#[component]
pub fn StructureTree(doc: HexDoc) -> impl IntoView {
    let entries = TEMPLATE
        .iter()
        .map(|node| {
            if node.children.is_empty() {
                AnyView::new(view! { StructureField(doc = doc, node = node.clone(), depth = 0) })
            } else {
                AnyView::new(view! { StructureChunk(doc = doc, node = node.clone()) })
            }
        })
        .collect::<Vec<_>>();
    let chunks = TEMPLATE.len() - 1;

    view! {
        column(class = "hexed-tree") {
            row(class = "hexed-pane-head") {
                text(class = "hexed-pane-head__title") {"Structure"}
                spacer()
                text(class = "hexed-pane-head__meta") {{format!("PNG · {chunks} chunks")}}
            }
            scroll(class = "hexed-tree__scroll") {
                column(class = "hexed-tree__list", a11y:role = {Role::Tree}, a11y:label = "Structure") {
                    {entries}
                }
            }
        }
    }
}
