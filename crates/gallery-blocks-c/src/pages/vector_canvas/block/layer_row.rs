use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::layer_rename::LayerRenameProps;
use super::shape::Kind;
use super::studio::Studio;
use super::tree;

/// Every row is this tall, so a row's place is its index times this.
pub const ROW: f64 = 30.0;
/// How far each level of the tree is indented.
const INDENT: f64 = 14.0;

/// One layer in the tree: a twisty for containers, the kind's icon, the name, and lock and
/// visibility toggles that show on hover or while they are on. Clicking selects it, Shift adds
/// it to the selection, and a double-click renames it in place.
#[component]
pub fn LayerRow(studio: Studio, id: u32, rows: Memo<Vec<(u32, usize)>>) -> impl IntoView {
    let shape = Memo::new(move |_| studio.shape(id));
    let kind = studio
        .shape_untracked(id)
        .map_or(Kind::Rectangle, |s| s.kind);
    let place = move || rows.with(|r| r.iter().position(|row| row.0 == id).unwrap_or(0));
    let depth = move || rows.with(|r| r.iter().find(|row| row.0 == id).map_or(0, |row| row.1));
    let name = move || shape.with(|s| s.as_ref().map(|s| s.name.clone()).unwrap_or_default());
    let flag = |on: bool| on.then(|| "true".to_owned());
    let selected = move || studio.is_selected(id);
    // Inside a selected container: tinted, lighter than the selection itself.
    let within = move || {
        let picked = studio.selection.get();
        studio
            .shapes
            .with(|s| tree::ancestors(s, id).iter().any(|a| picked.contains(a)))
    };
    let visible = move || shape.with(|s| s.as_ref().is_some_and(|s| s.visible));
    let locked = move || shape.with(|s| s.as_ref().is_some_and(|s| s.locked));
    let open = move || !studio.collapsed.with(|c| c.contains(&id));
    let renaming = move || studio.renaming.get() == Some(id);

    view! {
        control(
            class = "vc-layer",
            tabindex = Focus::Programmatic,
            attr:data-kind = kind.key(),
            attr:data-selected = move || flag(selected()),
            attr:data-within = move || flag(within()),
            attr:data-hidden = move || flag(!visible()),
            attr:data-locked = move || flag(locked()),
            attr:data-renaming = move || flag(renaming()),
            style:transform = move || Some(format!("translateY({}px)", place() as f64 * ROW)),
            // The indent is a custom property, so the rename field can line up with the name.
            var:--vc-indent = move || Some(format!("{}px", depth() as f64 * INDENT)),
            a11y:role = {Role::TreeItem},
            a11y:label = move || name(),
            a11y:selected = move || selected(),
            on:click = move |ev| {
                if ev.modifiers.shift() {
                    studio.toggle_selected(id);
                } else {
                    studio.select_only(vec![id]);
                }
            },
            on:double_click = move |_| studio.renaming.set(Some(id)),
            on:pointer_enter = move |_| studio.hover.set(Some(id)),
            on:pointer_leave = move |_| {
                if studio.hover.get_untracked() == Some(id) {
                    studio.hover.set(None);
                }
            }
        ) {
            {if kind.is_container() {
                AnyView::new(view! {
                    control(
                        class = "vc-layer__twisty",
                        attr:data-open = move || flag(open()),
                        a11y:label = move || if open() { "Fold" } else { "Unfold" },
                        on:click:stop = move |_| studio.collapsed.update(|c| {
                            if let Some(at) = c.iter().position(|&f| f == id) {
                                c.remove(at);
                            } else {
                                c.push(id);
                            }
                        })
                    ) {
                        Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                    }
                })
            } else {
                AnyView::new(view! { box(class = "vc-layer__twisty") })
            }}
            box(class = "vc-layer__icon") {
                Lucide(icon = kind.icon(), size = IconSize::Sm)
            }
            text(class = "vc-layer__name") {{move || name()}}
            // The toggles float over the end of the name, so the name has the row's whole
            // width until the pointer comes or a toggle is on.
            row(class = "vc-layer__actions") {
                control(
                    class = "vc-layer__toggle",
                    attr:data-on = move || flag(locked()),
                    a11y:label = move || if locked() { "Unlock" } else { "Lock" },
                    on:click:stop = move |_| studio.toggle_locked(id)
                ) {
                    stack(class = "vc-layer__glyphs") {
                        box(class = "vc-layer__glyph", attr:data-shown = move || flag(!locked())) {
                            Lucide(icon = lucide::LOCK_OPEN, size = IconSize::Sm)
                        }
                        box(class = "vc-layer__glyph", attr:data-shown = move || flag(locked())) {
                            Lucide(icon = lucide::LOCK, size = IconSize::Sm)
                        }
                    }
                }
                control(
                    class = "vc-layer__toggle",
                    attr:data-on = move || flag(!visible()),
                    a11y:label = move || if visible() { "Hide" } else { "Show" },
                    on:click:stop = move |_| studio.toggle_visible(id)
                ) {
                    stack(class = "vc-layer__glyphs") {
                        box(class = "vc-layer__glyph", attr:data-shown = move || flag(visible())) {
                            Lucide(icon = lucide::EYE, size = IconSize::Sm)
                        }
                        box(class = "vc-layer__glyph", attr:data-shown = move || flag(!visible())) {
                            Lucide(icon = lucide::EYE_OFF, size = IconSize::Sm)
                        }
                    }
                }
            }
            // The field is laid over the name rather than replacing it, so the row keeps its
            // layout while it is renamed.
            if move || renaming() {
                LayerRename(studio = studio, id = id, name = studio.shape_untracked(id).map(|s| s.name).unwrap_or_default())
            } else {}
        }
    }
}
