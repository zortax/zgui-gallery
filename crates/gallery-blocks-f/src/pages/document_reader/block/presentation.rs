use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui_primitives::prelude::FocusScopeProps;

use super::keys::on_present_key;
use super::model::{PAGE_H, PAGE_W};
use super::page_sheet::PageSheetProps;
use super::reader::Reader;

/// Room left around the page while presenting, in CSS pixels.
const MARGIN: f32 = 28.0;

/// Presenting: one page at a time on black, as large as the reader's window allows. It is built
/// when presenting starts and gone when it stops.
#[component]
pub fn Presentation(reader: Reader) -> impl IntoView {
    view! {
        if move || reader.presenting.get().is_some() {
            Stage(reader = reader)
        } else {}
    }
}

/// The stage takes the focus for its keys, and measures itself to fit the page. A press on the
/// left third goes back a page and anywhere else on; each page fades in as it arrives. It covers
/// the reader, so a focus trap keeps Tab from wandering into the controls beneath it.
#[component]
fn Stage(reader: Reader) -> impl IntoView {
    let stage = NodeRef::new();
    let size = stage.observe_border_size();
    let focus = RenderEffect::new(move |_| {
        if stage.get().is_some() {
            stage.focus();
        }
    });
    on_cleanup_local(move || drop(focus));
    let scale = move || {
        let px = stage.scale();
        size.get().map_or(0.0, |s| {
            let (w, h) = (
                s.width.0 / px - 2.0 * MARGIN,
                s.height.0 / px - 2.0 * MARGIN,
            );
            (w / PAGE_W).min(h / PAGE_H).max(0.1)
        })
    };
    let pages = reader.page_count();
    let counter = move || {
        let page = reader.presenting.get().unwrap_or(0);
        format!("{} / {pages}", page + 1)
    };

    view! {
        FocusScope(options = FocusTrapOptions::MODAL, class = "reader-present") {
            box(
                class = "reader-present__stage",
                node_ref = stage,
                // The one stop inside the trap, so Tab stays on the stage and its keys keep working.
                tabindex = Focus::Sequential,
                a11y:role = {Role::Dialog},
                a11y:label = "Presentation",
                a11y:description = "Arrow keys move a page, Escape stops presenting",
                on:key_down = move |ev| on_present_key(reader, ev),
                on:click = move |ev| {
                    let third = stage.window_bounds().map_or(0.0, |b| {
                        (b.origin.x.0 + b.size.width.0 / 3.0) / stage.scale()
                    });
                    reader.present_step(if ev.position.x.0 < third { -1 } else { 1 });
                }
            ) {
                for page in move || reader.presenting.get().into_iter().collect::<Vec<_>>(), key = |p: &usize| *p {
                    box(
                        class = "reader-present__slot",
                        style:width = move || Some(format!("{}px", PAGE_W * scale())),
                        style:height = move || Some(format!("{}px", PAGE_H * scale()))
                    ) {
                        box(class = "reader-present__sheet", style:transform = move || Some(format!("scale({})", scale()))) {
                            PageSheet(reader = reader, page = page, live = false)
                        }
                    }
                }
                row(class = "reader-present__hud") {
                    text(class = "reader-present__count") {{counter}}
                    text(class = "reader-present__hint") {"← → to move · Esc to stop"}
                }
            }
        }
    }
}
