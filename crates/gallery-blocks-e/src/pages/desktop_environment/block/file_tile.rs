use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::folder_glyph::FolderGlyphProps;
use super::places::{Item, Kind, Place};

/// A file or folder in the Files grid. A press selects it; a double-click or Enter opens a
/// folder that Files can show.
#[component]
pub fn FileTile(
    item: Item,
    selected: RwSignal<Option<String>, LocalStorage>,
    place: RwSignal<Place, LocalStorage>,
) -> impl IntoView {
    let name = StoredValue::new_local(item.name.clone());
    let is_selected = move || name.with_value(|name| selected.with(|s| s.as_ref() == Some(name)));
    let opens = item.opens;
    let open = move || {
        if let Some(folder) = opens {
            place.set(folder);
        }
    };
    let icon = if item.kind == Kind::Folder {
        AnyView::new(view! { FolderGlyph(class = "de-folder--small") })
    } else {
        AnyView::new(view! {
            box(class = "de-file", attr:data-kind = item.kind.id()) {
                Lucide(icon = item.kind.icon(), size = IconSize::Md)
            }
        })
    };

    view! {
        control(
            class = "de-files__tile",
            tabindex = Focus::Sequential,
            attr:data-selected = move || Some(is_selected().to_string()),
            a11y:role = {Role::Button},
            a11y:label = item.name.clone(),
            a11y:selected = is_selected,
            on:pointer_down = move |ev| {
                ev.stop_propagation();
                selected.set(Some(name.get_value()));
            },
            on:double_click = move |_| open(),
            on:key_down = move |ev| {
                if matches!(ev.key, Key::Named(NamedKey::Enter)) {
                    ev.prevent_default();
                    open();
                }
            }
        ) {
            box(class = "de-files__icon") {{icon}}
            box(class = "de-files__name") { text {{item.name.clone()}} }
        }
    }
}
