use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::*;

use super::header_key::HeaderKeyProps;
use super::kv::{Field, KV_ROW, KvList};
use super::kv_grid::GridKind;

/// One line of a grid. `Presence` keeps a removed line mounted while it fades out, and the
/// list forgets it once it is gone.
#[component]
pub fn KvRow(list: KvList, id: u32, kind: GridKind, on_edit: UnsyncCallback<()>) -> impl IntoView {
    let present = Signal::derive_local(move || list.index(id).is_some());
    let surface = NodeRef::new();
    view! {
        Presence(present = present, surface = surface) {
            KvLine(list = list, id = id, kind = kind, on_edit = on_edit, surface = surface)
        }
    }
}

#[component]
fn KvLine(
    list: KvList,
    id: u32,
    kind: GridKind,
    on_edit: UnsyncCallback<()>,
    surface: NodeRef,
) -> impl IntoView {
    let presence = use_presence();
    on_cleanup_local(move || list.gone(id));
    // Where the line is, or where it was while it fades out.
    let index =
        Memo::new(move |last: Option<&usize>| list.index(id).or(last.copied()).unwrap_or(0));
    let place = move || Some(format!("translateY({}px)", index.get() as f32 * KV_ROW));
    let trailing = Signal::derive_local(move || list.is_trailing(id));
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let field = move |f: Field| {
        Binding::controlled(
            Signal::derive_local(move || {
                list.row(id)
                    .map(|r| match f {
                        Field::Key => r.pair.key,
                        Field::Value => r.pair.value,
                        Field::Note => r.pair.note,
                    })
                    .unwrap_or_default()
            }),
            move |text: String| {
                list.write(id, f, text);
                on_edit.run(());
            },
        )
    };
    let checked = Binding::controlled(
        Signal::derive_local(move || {
            let on = list.row(id).is_some_and(|r| r.pair.enabled) && !list.is_trailing(id);
            if on { Checked::Yes } else { Checked::No }
        }),
        move |c: Checked| {
            list.toggle(id, c == Checked::Yes);
            on_edit.run(());
        },
    );
    let (noun, placeholder) = match kind {
        GridKind::Params => ("parameter", "Add a parameter"),
        GridKind::Headers => ("header", "Add a header"),
    };
    let name = move || {
        list.row(id)
            .map(|r| r.pair.key)
            .filter(|k| !k.is_empty())
            .unwrap_or_else(|| format!("new {noun}"))
    };

    view! {
        row(
            node_ref = surface,
            class = "apic-kv__row",
            style:transform = place,
            attr:data-state = move || presence.map(|p| p.state_name().to_owned()),
            attr:data-trailing = move || on(trailing.get()),
            attr:data-off = move || on(list.row(id).is_some_and(|r| !r.pair.enabled)),
            a11y:role = {Role::Row}
        ) {
            box(class = "apic-kv__check") {
                Checkbox(checked = checked, disabled = trailing, a11y:label = move || format!("Send {}", name()))
            }
            {match kind {
                GridKind::Params => AnyView::new(view! {
                    Input(value = field(Field::Key), placeholder = placeholder, class = "apic-kv__input apic-kv__key", a11y:label = format!("{noun} name"))
                }),
                GridKind::Headers => AnyView::new(view! {
                    HeaderKey(list = list, id = id, placeholder = placeholder)
                }),
            }}
            Input(value = field(Field::Value), placeholder = "Value", class = "apic-kv__input apic-kv__value", a11y:label = move || format!("Value of {}", name()))
            Input(value = field(Field::Note), placeholder = "Description", class = "apic-kv__input apic-kv__note", a11y:label = move || format!("Description of {}", name()))
            box(class = "apic-kv__action") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "apic-kv__remove",
                    disabled = trailing,
                    a11y:label = move || format!("Remove {}", name()),
                    on:click = move |_| {
                        list.remove(id);
                        on_edit.run(());
                    }
                ) {
                    Lucide(icon = lucide::TRASH_2, size = IconSize::Sm)
                }
            }
        }
    }
}
