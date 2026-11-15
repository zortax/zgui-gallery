use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::THREADS;
use super::geometry::LABEL_MIN;
use super::session::Session;
use super::span_label::SpanLabelProps;

/// The names on the spans. A canvas draws no text, so every span wide enough for a name gets a
/// text element over it: the memo lists only the visible ones, culled per lane by binary search,
/// and the keyed list keeps a label as long as its span stays on screen, so a pan moves labels
/// and a zoom adds or drops only those crossing the width threshold.
#[component]
pub fn SpanLabels(session: Session) -> impl IntoView {
    let visible = Memo::new(move |_| {
        let (view, width) = (session.view.get(), session.width.get());
        let capture = capture();
        let min = LABEL_MIN / width.max(1.0) * view.len();
        let mut ids = Vec::new();
        for (thread, info) in THREADS.iter().enumerate() {
            for depth in 0..info.depth {
                ids.extend(
                    capture
                        .visible(thread, depth, view.start, view.end)
                        .iter()
                        .copied()
                        .filter(|id| {
                            let span = capture.span(*id);
                            span.end.min(view.end) - span.start.max(view.start) >= min
                        }),
                );
            }
        }
        ids
    });

    view! {
        box(class = "prof-layer prof-labels") {
            for id in move || visible.get(), key = |id: &u32| *id {
                SpanLabel(session = session, id = id)
            }
        }
    }
}
