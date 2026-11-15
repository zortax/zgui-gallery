use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::active_item::ActiveItem;
use super::editor::Editor;
use super::model::Kind;
use super::outline::Row;
use super::outliner_rename::OutlinerRenameProps;

/// Every row is this tall, so a row's place is its index times this.
pub const ROW: f64 = 28.0;
/// How far each level of the tree is indented.
const INDENT: f64 = 10.0;

/// One row of the outliner: a twisty on the folders, an icon, the name, a detail at the end,
/// and on objects an eye that hides and shows them. A click picks the row, a double-click on an
/// object renames it in place.
#[component]
pub fn OutlinerRow(
    editor: Editor,
    row: Row,
    rows: Memo<Vec<Row>>,
    active: ActiveItem,
    /// The tree, which takes the focus when a row is pressed.
    list: NodeRef,
) -> impl IntoView {
    let node = NodeRef::new();
    let place = move || rows.with(|r| r.iter().position(|x| *x == row).unwrap_or(0));
    let selected = move || editor.cursor.get() == row;
    active.track(node, selected);
    let flag = |on: bool| on.then(|| "true".to_owned());
    let id = match row {
        Row::Object(id) => Some(id),
        _ => None,
    };
    let object = Memo::new(move |_| id.and_then(|id| editor.object(id)));
    let name = move || match row {
        Row::Scene => "Scene".to_owned(),
        Row::Camera => "Camera".to_owned(),
        Row::Sun => "Sun".to_owned(),
        Row::Objects => "Objects".to_owned(),
        Row::Object(_) => object.with(|o| o.as_ref().map(|o| o.name.clone()).unwrap_or_default()),
    };
    let open = move || !editor.folded.with(|f| f.contains(&row));
    let icon = Signal::derive_local(move || match row {
        Row::Scene => lucide::CLAPPERBOARD,
        Row::Camera => lucide::VIDEO,
        Row::Sun => lucide::SUN,
        Row::Objects if open() => lucide::FOLDER_OPEN,
        Row::Objects => lucide::FOLDER,
        Row::Object(_) => object
            .with(|o| o.as_ref().map_or(Kind::Cube, |o| o.kind))
            .icon(),
    });
    // A detail at the end of the row; objects have their eye there instead.
    let detail = move || match row {
        Row::Scene => "Layout".to_owned(),
        Row::Camera => if editor.camera.get().ortho {
            "Ortho"
        } else {
            "Persp"
        }
        .to_owned(),
        Row::Sun => format!("{:.0}°", editor.world.get().sun_elevation),
        Row::Objects => format!("{}", editor.objects.with(Vec::len)),
        Row::Object(_) => String::new(),
    };
    let detail = id
        .is_none()
        .then(|| view! { text(class = "sv-row__detail") {{move || detail()}} }.into_view());
    let visible = move || object.with(|o| o.as_ref().is_none_or(|o| o.visible));
    let eye_label = move || {
        if visible() {
            "Hide in viewport"
        } else {
            "Show in viewport"
        }
    };
    let renaming = move || id.is_some() && editor.renaming.get() == id;
    let kind_key = match row {
        Row::Object(_) => "object".to_owned(),
        other => other.key(),
    };
    let expandable = if row.is_folder() {
        Attrs::new().a11y_from(A11yBinding::unspecified().expanded(open))
    } else {
        Attrs::new()
    };

    view! {
        row(
            node_ref = node,
            class = "sv-row",
            // A class per row, so a test can point at one.
            class = format!("sv-row-{}", row.key()),
            attr:data-selected = move || flag(selected()),
            attr:data-hidden = move || flag(!visible()),
            attr:data-renaming = move || flag(renaming()),
            style:transform = move || Some(format!("translateY({}px)", place() as f64 * ROW)),
            var:--sv-indent = {format!("{}px", row.depth() as f64 * INDENT)},
            a11y:role = {Role::TreeItem},
            a11y:label = move || name(),
            a11y:selected = move || selected(),
            {..expandable},
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    list.focus();
                    editor.select_row(row);
                }
            },
            on:double_click = move |_| {
                if let Some(id) = id {
                    editor.renaming.set(Some(id));
                }
            }
        ) {
            {if row.is_folder() {
                AnyView::new(view! {
                    // Pointer targets only: the tree is one tab stop, and Left and Right fold.
                    control(
                        class = "sv-row__twisty",
                        tabindex = Focus::Programmatic,
                        attr:data-open = move || flag(open()),
                        a11y:label = move || if open() { "Fold" } else { "Unfold" },
                        on:pointer_down:stop = move |_| {},
                        on:click:stop = move |_| editor.toggle_fold(row)
                    ) {
                        Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                    }
                })
            } else {
                AnyView::new(view! { box(class = "sv-row__twisty") })
            }}
            box(class = "sv-row__icon", attr:data-kind = kind_key) {
                Lucide(icon = icon, size = IconSize::Sm)
            }
            text(class = "sv-row__name") {{move || name()}}
            {detail}
            {id.map(|id| view! {
                // H does the same from the keyboard.
                control(
                    class = "sv-row__eye",
                    tabindex = Focus::Programmatic,
                    attr:data-off = move || flag(!visible()),
                    a11y:label = eye_label,
                    on:pointer_down:stop = move |_| {},
                    on:click:stop = move |_| editor.toggle_visible(id)
                ) {
                    stack {
                        box(class = "sv-alt", attr:data-shown = move || flag(visible())) {
                            Lucide(icon = lucide::EYE, size = IconSize::Sm)
                        }
                        box(class = "sv-alt", attr:data-shown = move || flag(!visible())) {
                            Lucide(icon = lucide::EYE_OFF, size = IconSize::Sm)
                        }
                    }
                }
            }.into_view())}
            // The field is laid over the name rather than replacing it, so the row keeps its
            // layout while it is renamed.
            if move || renaming() {
                OutlinerRename(editor = editor, id = id.unwrap_or(0), name = name(), list = list)
            } else {}
        }
    }
}
