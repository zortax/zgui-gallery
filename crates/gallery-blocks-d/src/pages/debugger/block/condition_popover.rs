use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::overlay::OverlayState;
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Binding, Placement, Side};

use super::session::Session;
use super::sources::FileId;

/// The condition field, its reserved hint line, and Cancel and Save.
#[component]
fn ConditionForm(session: Session) -> impl IntoView {
    let c = session.condition;
    let focus = RenderEffect::new(move |_| {
        if c.input.get().is_some() {
            c.input.focus();
        }
    });
    on_cleanup_local(move || drop(focus));
    let invalid = Signal::derive_local(move || c.problem().is_some());
    let place = move || format!("{}:{}", c.file.get().name(), c.line.get() + 1);
    let hint = move || {
        c.problem()
            .unwrap_or_else(|| "Stops here only when this is true.".to_owned())
    };

    view! {
        column(class = "dbg-cond__form") {
            row(class = "dbg-cond__head") {
                text(class = "dbg-cond__title") {"Breakpoint condition"}
                text(class = "dbg-cond__place") {{move || place()}}
            }
            Input(
                value = c.draft,
                node_ref = c.input,
                invalid = invalid,
                placeholder = "e.g. b == 0",
                class = "dbg-cond__input",
                a11y:label = "Condition",
                on:key_down = move |ev| {
                    if ev.key == Key::Named(NamedKey::Enter) {
                        session.save_condition();
                        ev.prevent_default();
                        ev.stop_propagation();
                    }
                }
            )
            // Always there and one line high: an error replaces the hint in the same place.
            text(class = "dbg-cond__hint", attr:data-error = move || invalid.get().then(|| "true".to_owned())) {{move || hint()}}
            row(class = "dbg-cond__actions") {
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "dbg-cond__cancel", on:click = move |_| session.close_condition()) {"Cancel"}
                Button(size = ButtonSize::Sm, class = "dbg-cond__save", disabled = invalid, on:click = move |_| session.save_condition()) {"Save"}
            }
        }
    }
}

/// The popover a conditional breakpoint is set in, anchored to its line in this file's editor.
///
/// The anchor is a box placed over the line's gutter, at the height the editor reports for the
/// line; the popover's open state is the session's, through an overlay state of its own that
/// names that box as what it is anchored to.
#[component]
pub fn ConditionPopover(session: Session, file: FileId) -> impl IntoView {
    let c = session.condition;
    let anchor = NodeRef::new();
    let open = Signal::derive_local(move || c.open.get() && c.file.get() == file);
    let binding = Binding::controlled(open, move |open: bool| {
        if !open {
            session.close_condition();
        }
    });
    OverlayState::new(binding, false, None)
        .anchored_to(anchor)
        .provide();

    view! {
        box(
            node_ref = anchor,
            class = "dbg-cond-anchor",
            style:top = move || Some(format!("{}px", c.top.get())),
            style:height = move || Some(format!("{}px", c.height.get()))
        )
        PopoverContent(placement = Placement::new(Side::Bottom, Align::Start), class = "dbg-cond") {
            ConditionForm(session = session)
        }
    }
}
