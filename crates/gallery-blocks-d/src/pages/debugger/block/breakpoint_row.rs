use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::session::Session;

/// The height of one breakpoint row, in CSS pixels.
pub const BP_ROW: f32 = 26.0;

/// One breakpoint: its box, where it is, its condition, and how often it was hit.
///
/// A press shows its line in the editor; a double-click edits its condition. The hit count sits
/// in a slot sized for three digits, and the edit and remove buttons are always laid out and
/// only fade in, so nothing moves under the pointer.
#[component]
pub fn BreakpointRow(session: Session, id: u32) -> impl IntoView {
    let bps = session.breakpoints;
    let bp = Memo::new(move |_| bps.get(id));
    let index = move || {
        bps.list
            .with(|l| l.iter().position(|b| b.id == id))
            .unwrap_or(0)
    };
    let place = move || Some(format!("translateY({}px)", index() as f32 * BP_ROW));
    let enabled = move || bp.with(|b| b.as_ref().is_some_and(|b| b.enabled));
    let checked = Binding::controlled(
        Signal::derive_local(move || if enabled() { Checked::Yes } else { Checked::No }),
        move |c: Checked| bps.set_enabled(id, c == Checked::Yes),
    );
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let file = move || bp.with(|b| b.as_ref().map(|b| b.file.name()).unwrap_or_default());
    let line = move || bp.with(|b| b.as_ref().map_or(0, |b| b.line + 1));
    let condition = move || bp.with(|b| b.as_ref().and_then(|b| b.condition.clone()));
    let hits = move || bp.with(|b| b.as_ref().map_or(0, |b| b.hits));
    let reveal = move || {
        if let Some(b) = bp.get_untracked() {
            bps.selected.set(Some(id));
            session.reveal(b.file, b.line);
        }
    };

    view! {
        row(
            class = "dbg-row dbg-bp",
            style:transform = place,
            attr:data-selected = move || on(bps.selected.get() == Some(id)),
            attr:data-enabled = move || on(enabled()),
            attr:data-conditional = move || on(condition().is_some()),
            a11y:role = {Role::ListItem},
            a11y:label = move || format!("{}:{}", file(), line()),
            on:click = move |_| reveal(),
            on:double_click = move |_| {
                if let Some(b) = bp.get_untracked() {
                    session.edit_condition(b.file, b.line);
                }
            }
        ) {
            // The box only enables; it does not also show the line, as a press elsewhere on the row does.
            Checkbox(
                checked = checked,
                class = "dbg-bp__check",
                a11y:label = move || format!("Enable {}:{}", file(), line()),
                on:click = move |ev| ev.stop_propagation()
            )
            box(class = "dbg-bp__dot")
            text(class = "dbg-bp__file") {{move || file()}}
            text(class = "dbg-bp__line") {{move || format!(":{}", line())}}
            text(class = "dbg-bp__cond") {{move || condition().map(|c| format!("if {c}")).unwrap_or_default()}}
            row(class = "dbg-bp__tools") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "dbg-bp__edit",
                    a11y:label = "Edit condition",
                    on:click = move |ev| {
                        if let Some(b) = bp.get_untracked() {
                            session.edit_condition(b.file, b.line);
                        }
                        ev.stop_propagation();
                    }
                ) {
                    Lucide(icon = lucide::PENCIL, size = IconSize::Sm)
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "dbg-bp__remove",
                    a11y:label = "Remove breakpoint",
                    on:click = move |ev| {
                        bps.remove(id);
                        ev.stop_propagation();
                    }
                ) {
                    Lucide(icon = lucide::X, size = IconSize::Sm)
                }
            }
            text(class = "dbg-bp__hits", a11y:label = move || format!("Hit {} times", hits())) {{move || hits().to_string()}}
        }
    }
}
