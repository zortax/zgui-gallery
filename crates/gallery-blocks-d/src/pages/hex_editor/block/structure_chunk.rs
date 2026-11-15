use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Node;
use super::decode::hex_offset;
use super::doc::HexDoc;
use super::structure_field::StructureFieldProps;

/// A chunk of the template, folded over its fields.
#[component]
pub fn StructureChunk(doc: HexDoc, node: Node) -> impl IntoView {
    let open = RwSignal::new_local(node.name == "IHDR");
    let (start, len) = (node.start, node.len);
    let within = move || {
        let at = doc.anchor.get().min(doc.cursor.get());
        (at >= start && at < start + len).then(|| "true".to_owned())
    };
    let fields = node
        .children
        .iter()
        .map(|field| {
            view! { StructureField(doc = doc, node = field.clone(), depth = 1) }.into_view()
        })
        .collect::<Vec<_>>();

    view! {
        Collapsible(open = open, class = "hexed-chunk") {
            row(
                class = "hexed-node hexed-node--chunk",
                attr:data-band = Some(node.band.key().to_owned()),
                attr:data-within = within
            ) {
                CollapsibleTrigger(
                    class = "hexed-node__toggle",
                    a11y:label = format!("Show the fields of {}", node.name)
                ) {
                    Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                }
                control(
                    class = "hexed-node__label",
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::TreeItem},
                    a11y:label = format!("{} chunk, {} bytes at {}", node.name, len, hex_offset(start)),
                    on:click = move |_| doc.select_range(start, len)
                ) {
                    box(class = "hexed-node__swatch")
                    text(class = "hexed-node__name hexed-node__name--chunk") {{node.name.clone()}}
                    text(class = "hexed-node__value") {{node.value.clone()}}
                }
            }
            CollapsibleContent {
                column(class = "hexed-chunk__fields") {{fields}}
            }
        }
    }
}
