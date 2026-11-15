use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::bin_row::BinRowProps;
use super::bin_tile::BinTileProps;
use super::data::MEDIA;
use super::editor::Editor;
use super::kinds::BinView;
use super::pointer::flag;

/// The project's sources, as a list or as a grid of thumbnails. Both views are built once and
/// stacked in one cell; switching cross-fades them, so the pane keeps its size and each view
/// its scroll position.
#[component]
pub fn MediaBin(editor: Editor) -> impl IntoView {
    let view_mode = Binding::controlled(
        Signal::derive_local(move || {
            let name = match editor.bin_view.get() {
                BinView::List => "list",
                BinView::Grid => "grid",
            };
            vec![name.to_owned()]
        }),
        move |value: Vec<String>| {
            let mode = match value.first().map(String::as_str) {
                Some("grid") => BinView::Grid,
                Some("list") => BinView::List,
                _ => return,
            };
            Editor::put(editor.bin_view, mode);
        },
    );
    let shown = move |mode: BinView| flag(editor.bin_view.get() == mode);
    let rows = (0..MEDIA.len())
        .map(|media| view! { BinRow(editor = editor, media = media) }.into_view())
        .collect::<Vec<_>>();
    let tiles = (0..MEDIA.len())
        .map(|media| view! { BinTile(editor = editor, media = media) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "vt-bin") {
            row(class = "vt-pane-head vt-bin__head") {
                text(class = "vt-pane-head__title") {"Media"}
                text(class = "vt-pane-head__meta") {{MEDIA.len().to_string()}}
                spacer()
                ToggleGroup(
                    value = view_mode,
                    size = ToggleSize::Sm,
                    label = "Bin view",
                    class = "vt-bin__views"
                ) {
                    ToggleGroupItem(value = "list", label = "List", class = "vt-bin__as-list") {
                        Lucide(icon = lucide::LIST, size = IconSize::Sm)
                    }
                    ToggleGroupItem(value = "grid", label = "Thumbnails", class = "vt-bin__as-grid") {
                        Lucide(icon = lucide::LAYOUT_GRID, size = IconSize::Sm)
                    }
                }
            }
            box(class = "vt-bin__views-stack") {
                column(class = "vt-bin__list", attr:data-shown = move || shown(BinView::List)) {
                    {rows}
                }
                box(class = "vt-bin__grid", attr:data-shown = move || shown(BinView::Grid)) {
                    {tiles}
                }
            }
        }
    }
}
