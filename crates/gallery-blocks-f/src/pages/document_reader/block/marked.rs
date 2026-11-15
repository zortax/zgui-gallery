use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::model::Txt;
use super::reader::{Reader, flag};

/// A run of text with the search's matches marked in it, as inline text that wraps.
///
/// Each run keeps a memo of its own matches, so typing a query rebuilds only the runs whose
/// matches changed; stepping to another match touches only the runs that have any. A mark
/// changes the background behind the letters and nothing about them, so marking a word never
/// moves a line break. A thumbnail shows the plain text.
#[component]
pub fn Marked(reader: Reader, txt: Txt, live: bool) -> impl IntoView {
    if !live {
        return AnyView::new(txt.text);
    }
    let ranges = Memo::new(move |_| reader.search.ranges(txt.id));
    AnyView::new(move || {
        let ranges = ranges.get();
        if ranges.is_empty() {
            return vec![AnyView::new(txt.text)];
        }
        let current = reader.search.current.get();
        let text = txt.text;
        let mut runs = Vec::new();
        let mut at = 0;
        for (start, end, index) in ranges {
            if start > at {
                runs.push(AnyView::new(&text[at..start]));
            }
            let is_current = current == Some(index);
            runs.push(AnyView::new(view! {
                text(
                    class = "reader-hit",
                    attr:data-current = flag(is_current)
                ) {{&text[start..end]}}
            }));
            at = end;
        }
        if at < text.len() {
            runs.push(AnyView::new(&text[at..]));
        }
        runs
    })
}

/// A handle for the element of a run of text, recorded with the reader when the run is on a
/// page in the view, so search and the highlighter can find where it is.
pub fn text_node(reader: Reader, txt: Txt, live: bool) -> NodeRef {
    let node = NodeRef::new();
    if live {
        reader.register_text(txt.id, node);
    }
    node
}
