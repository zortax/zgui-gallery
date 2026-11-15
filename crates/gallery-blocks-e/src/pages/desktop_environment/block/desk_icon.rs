use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::desktop::Desktop;
use super::folder_glyph::FolderGlyphProps;
use super::icons::{DeskIcon, IconKind, cell};
use super::places::Place;

/// One desktop icon. It is placed in its grid cell with a transform, so arranging the icons
/// slides each to its new cell. A press selects it, Ctrl+press adds it to the selection, and a
/// double-click or Enter opens it in Files.
#[component]
pub fn DeskIconView(desktop: Desktop, icon: DeskIcon) -> impl IntoView {
    let icons = desktop.icons;
    let id = icon.id;
    let slot = move || {
        icons
            .list
            .with(|list| list.iter().find(|i| i.id == id).map_or(0, |i| i.slot))
    };
    let place = move || {
        let c = cell(slot());
        Some(format!("translate({}px, {}px)", c.x, c.y))
    };
    let selected = move || icons.is_selected(id);
    let open = move || {
        desktop.show_place(match icon.kind {
            IconKind::Home => Place::Home,
            IconKind::Project => Place::Gallery,
            IconKind::Trash => Place::Trash,
            IconKind::Folder => Place::Desktop,
        });
    };
    let glyph = match icon.kind {
        IconKind::Home => AnyView::new(view! { FolderGlyph(emblem = lucide::HOUSE) }),
        IconKind::Project => AnyView::new(view! { FolderGlyph(emblem = lucide::GIT_BRANCH) }),
        IconKind::Folder => AnyView::new(view! { FolderGlyph() }),
        IconKind::Trash => AnyView::new(view! {
            box(class = "de-trash") { Lucide(icon = lucide::TRASH_2, size = IconSize::Lg) }
        }),
    };

    view! {
        control(
            class = "de-icon",
            tabindex = Focus::Sequential,
            style:transform = place,
            attr:data-selected = move || Some(selected().to_string()),
            a11y:role = {Role::Button},
            a11y:label = icon.name.clone(),
            a11y:selected = selected,
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    ev.stop_propagation();
                    icons.press(id, ev.modifiers.control());
                }
            },
            on:double_click = move |_| open(),
            on:key_down = move |ev| {
                if matches!(ev.key, Key::Named(NamedKey::Enter)) {
                    ev.prevent_default();
                    open();
                }
            }
        ) {
            box(class = "de-icon__tile") {{glyph}}
            box(class = "de-icon__label") { text {{icon.name.clone()}} }
        }
    }
}
