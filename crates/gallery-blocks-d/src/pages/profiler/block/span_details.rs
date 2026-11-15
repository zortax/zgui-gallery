use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::capture::capture;
use super::data::{FUNCS, THREADS};
use super::format::{duration, percent};
use super::session::Session;
use super::span_family::SpanFamilyProps;

/// The selected span: its facts on the left, the calls it is nested in and the calls it made on
/// the right.
///
/// With nothing selected the facts keep their rows, showing dashes, and fade out under a note
/// that fades in in the same cell; the pane has the same size either way.
#[component]
pub fn SpanDetails(session: Session) -> impl IntoView {
    let span = move || session.selected.get().map(|id| *capture().span(id));
    let fact = move |value: fn(&super::capture::Span) -> String| {
        move || span().map_or_else(|| "—".to_owned(), |s| value(&s))
    };
    let none = Signal::derive_local(move || session.selected.get().is_none());
    let empty = move || none.get().then(|| "true".to_owned());

    view! {
        row(class = "prof-details") {
            stack(class = "prof-details__facts-cell") {
                column(class = "prof-details__facts", attr:data-empty = empty) {
                    row(class = "prof-details__title") {
                        box(class = "prof-readout__swatch", attr:data-stage = move || span().map(|s| FUNCS[usize::from(s.func)].stage.key().to_owned()))
                        text(class = "prof-details__name") {{fact(|s| FUNCS[usize::from(s.func)].name.to_owned())}}
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Xs,
                            class = "prof-details__zoom",
                            disabled = none,
                            on:click = move |_| {
                                if let Some(id) = session.selected.get_untracked() {
                                    session.zoom_to_span(id);
                                }
                            }
                        ) {
                            Lucide(icon = lucide::FOCUS)
                            "Zoom to span"
                        }
                    }
                    box(class = "prof-facts") {
                        text(class = "prof-facts__key") {"Source"}
                        text(class = "prof-facts__value prof-facts__value--mono") {{fact(|s| FUNCS[usize::from(s.func)].source.to_owned())}}
                        text(class = "prof-facts__key") {"Thread"}
                        text(class = "prof-facts__value") {{fact(|s| THREADS[usize::from(s.thread)].name.to_owned())}}
                        text(class = "prof-facts__key") {"Frame"}
                        text(class = "prof-facts__value") {{fact(|s| {
                            let frame = capture().frames[usize::from(s.frame)];
                            format!("{} · {}", s.frame, duration(frame.time()))
                        })}}
                        text(class = "prof-facts__key") {"Start"}
                        text(class = "prof-facts__value") {{fact(|s| format!("{:.3} ms", s.start / 1_000.0))}}
                        text(class = "prof-facts__key") {"Duration"}
                        text(class = "prof-facts__value") {{fact(|s| duration(s.duration()))}}
                        text(class = "prof-facts__key") {"Self time"}
                        text(class = "prof-facts__value") {{fact(|s| format!("{} · {}", duration(s.self_time), percent(s.self_time, s.duration())))}}
                    }
                }
                column(class = "prof-details__empty", attr:data-on = empty) {
                    Lucide(icon = lucide::MOUSE_POINTER_CLICK)
                    text {"Click a span in the timeline to see where it sits and what it called."}
                }
            }
            SpanFamily(session = session)
        }
    }
}
