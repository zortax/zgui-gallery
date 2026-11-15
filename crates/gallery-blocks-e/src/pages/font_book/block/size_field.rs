use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;

/// How many pixels of scrubbing make one pixel of size.
const PX_PER_STEP: f32 = 3.0;

/// The size as a number field whose icon scrubs: drag it sideways to change the size, Shift
/// for five times the speed. What is typed is kept until Enter or leaving the field applies
/// it; Escape puts the size back, and the arrow keys step it.
#[component]
pub fn SizeField(book: Book) -> impl IntoView {
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let field = NodeRef::new();
    let show = move || draft.set(format!("{}", book.size.get_untracked()));
    // The field follows the size until it is focused.
    let follow = RenderEffect::new(move |_| {
        let text = format!("{}", book.size.get());
        if !editing.get_untracked() {
            draft.set(text);
        }
    });
    on_cleanup_local(move || drop(follow));
    let apply = move || {
        if let Ok(v) = draft.get_untracked().trim().parse::<f64>() {
            book.set_size(v);
        }
        show();
    };
    let nudge = move |by: f64| {
        book.set_size(book.size.get_untracked() + by);
        show();
        field.select_all();
    };

    // Where a scrub started, and the size then.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);

    view! {
        row(class = "fb-size") {
            control(
                class = "fb-size__scrub",
                // The field beside it takes the keys; the handle is for the pointer.
                tabindex = Focus::Programmatic,
                attr:data-scrubbing = move || scrubbing.get().then(|| "true".to_owned()),
                a11y:hidden = true,
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Primary) {
                        ev.capture_pointer();
                        grab.set_value(Some((ev.position.x.0, book.size.get_untracked())));
                        scrubbing.set(true);
                    }
                },
                on:pointer_move = move |ev| {
                    let Some((x0, start)) = grab.get_value() else { return };
                    let fast = if ev.modifiers.shift() { 5.0 } else { 1.0 };
                    let moved = f64::from((ev.position.x.0 - x0) / PX_PER_STEP) * fast;
                    book.set_size(start + moved);
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        grab.set_value(None);
                        scrubbing.set(false);
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                }
            ) {
                Lucide(icon = lucide::A_LARGE_SMALL, size = IconSize::Sm)
            }
            Input(
                node_ref = field,
                value = draft,
                label = "Size in pixels",
                class = "fb-size__input",
                on:focus_in = move |_| {
                    editing.set(true);
                    field.select_all();
                },
                on:focus_out = move |_| {
                    apply();
                    editing.set(false);
                },
                on:key_down = move |ev| {
                    let by = if ev.modifiers.shift() { 10.0 } else { 1.0 };
                    match &ev.key {
                        Key::Named(NamedKey::Enter) => {
                            apply();
                            field.select_all();
                        }
                        Key::Named(NamedKey::Escape) => {
                            show();
                            field.select_all();
                        }
                        Key::Named(NamedKey::ArrowUp) => nudge(by),
                        Key::Named(NamedKey::ArrowDown) => nudge(-by),
                        _ => return,
                    }
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            )
            text(class = "fb-size__unit") {"px"}
        }
    }
}
