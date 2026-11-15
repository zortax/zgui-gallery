use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::evaluate::Shown;
use super::session::Session;

/// The height of one watch row, in CSS pixels.
pub const WATCH_ROW: f32 = 24.0;

/// The field a watch expression is typed in, in the row's own place. It takes the focus with
/// the whole expression selected, so typing replaces it and an arrow key keeps it; Enter keeps
/// the text, Escape leaves the expression as it was, and leaving the field keeps it too.
#[component]
fn WatchEditor(session: Session) -> impl IntoView {
    let watch = session.watch;
    let node = NodeRef::new();
    let focus = RenderEffect::new(move |_| {
        if node.get().is_some() {
            node.set_value(&watch.draft.get_untracked());
            node.focus();
            node.select_all();
        }
    });
    on_cleanup_local(move || drop(focus));

    view! {
        Input(
            value = watch.draft,
            node_ref = node,
            placeholder = "Expression to watch",
            class = "dbg-watch__input",
            a11y:label = "Watch expression",
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    watch.commit();
                    ev.prevent_default();
                    ev.stop_propagation();
                }
                Key::Named(NamedKey::Escape) => {
                    watch.cancel();
                    ev.prevent_default();
                    ev.stop_propagation();
                }
                _ => {}
            },
            on:focus_out = move |_| watch.commit()
        )
    }
}

/// One watch expression and its value, or its error in the value's place.
#[component]
pub fn WatchRow(session: Session, id: u32) -> impl IntoView {
    let watch = session.watch;
    let place = move || {
        let at = watch
            .items
            .with(|i| i.iter().position(|i| i.id == id))
            .unwrap_or(0);
        Some(format!("translateY({}px)", at as f32 * WATCH_ROW))
    };
    let editing = move || watch.editing.get() == Some(id);
    let shown = Memo::new(move |_| session.watch_value(&watch.expr(id)));
    let (value, state) = (
        move || match shown.get() {
            Shown::Value { text, .. } => text,
            Shown::Error(error) => error,
            Shown::Unavailable => "not available".to_owned(),
        },
        move || match shown.get() {
            Shown::Value { tone, .. } => tone.name().to_owned(),
            Shown::Error(_) => "error".to_owned(),
            Shown::Unavailable => "none".to_owned(),
        },
    );
    let ty = move || match shown.get() {
        Shown::Value { ty, .. } => ty,
        _ => String::new(),
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        row(
            class = "dbg-row dbg-watch-row",
            style:transform = place,
            attr:data-selected = move || on(watch.selected.get() == Some(id)),
            attr:data-editing = move || on(editing()),
            a11y:role = {Role::ListItem},
            a11y:label = move || format!("{} {}", watch.expr(id), value()),
            on:pointer_down = move |_| watch.selected.set(Some(id)),
            on:double_click = move |ev| {
                watch.edit(id);
                ev.stop_propagation();
            }
        ) {
            stack(class = "dbg-watch-row__cell") {
                row(class = "dbg-watch-row__shown") {
                    text(class = "dbg-watch-row__expr") {{move || format!("{}:", watch.expr(id))}}
                    text(class = "dbg-watch-row__value", attr:data-tone = move || Some(state()), a11y:description = move || ty()) {{move || value()}}
                }
                if move || editing() {
                    WatchEditor(session = session)
                } else {}
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "dbg-watch-row__remove",
                a11y:label = "Remove expression",
                on:click = move |ev| {
                    watch.remove(id);
                    ev.stop_propagation();
                }
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
