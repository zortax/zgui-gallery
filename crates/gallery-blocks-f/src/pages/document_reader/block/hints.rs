use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::time::TimeoutHandle;
use zgui::{component, view};

use super::reader::{Reader, Tool, flag};

/// What the current tool does, in a pill floating at the foot of the view. Each tool's line
/// shares one cell with the others, and the pill fades out with the hand.
#[component]
pub fn ToolHint(reader: Reader) -> impl IntoView {
    let shows = move |tool: Tool| flag(reader.tool.get() == tool);
    view! {
        stack(
            class = "reader-pill reader-pill--tool",
            attr:data-shown = move || flag(reader.tool.get() != Tool::Hand),
            a11y:live = zgui::vocab::Live::Polite
        ) {
            text(attr:data-shown = move || shows(Tool::Highlight)) {"Drag across lines of text to highlight them · Esc to stop"}
            text(attr:data-shown = move || shows(Tool::Note)) {"Press on a page to pin a note there · Esc to stop"}
        }
    }
}

/// The zoom, in a pill over the middle of the view for a moment after Ctrl and the wheel
/// change it, since the toolbar's readout is far from the pointer.
#[component]
pub fn ZoomReadout(reader: Reader) -> impl IntoView {
    let shown = RwSignal::new_local(false);
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let timers = StoredValue::new_local(Timers::current());
    let flash = RenderEffect::new(move |first: Option<()>| {
        reader.zoom_flash.get();
        if first.is_none() {
            return;
        }
        shown.set(true);
        if let Some(timers) = timers.with_value(Clone::clone) {
            let handle = timers.set_timeout(Duration::from_millis(900), move || shown.set(false));
            timer.set_value(Some(handle));
        }
    });
    on_cleanup_local(move || drop(flash));
    view! {
        box(
            class = "reader-pill reader-pill--zoom",
            attr:data-shown = move || flag(shown.get())
        ) {{move || reader.percent()}}
    }
}
