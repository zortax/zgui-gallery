use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui::scroll_area::ScrollAreaContext;
use zgui_ui_primitives::Orientation;

type Slot = RwSignal<Option<ScrollAreaContext>, LocalStorage>;

const PARAGRAPH: &str = "A retained interface keeps its document between frames, so a change \
    touches only the nodes that depend on it. Layout, style and paint each cache what they can, \
    and a scroll moves fragments rather than rebuilding them.";

#[component]
pub fn ScrollAreaControlled() -> impl IntoView {
    install_stylesheet(
        "example-scroll-area-controlled",
        include_str!("controlled.css"),
    );
    // The area publishes its context to its children; one of them hands it out here.
    let area: Slot = RwSignal::new_local(None);
    let read = move || {
        area.get().map_or(0.0, |area| {
            let at = area.position();
            let room = at.content_size.height.0 - at.scrollport.height.0;
            if room > 0.0 {
                f64::from(at.offset.y.0 / room * 100.0)
            } else {
                100.0
            }
        })
    };
    let jump = move |to_end: bool| {
        if let Some(area) = area.get_untracked() {
            let end = area.position().content_size.height.0;
            area.scroll_to(Orientation::Vertical, if to_end { end } else { 0.0 });
        }
    };

    view! {
        column(class = "scroll-controlled") {
            row(class = "scroll-controlled__bar") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| jump(false)
                ) {"Top"}
                Progress(
                    value = Signal::derive_local(move || Some(read())),
                    label = "Read",
                    class = "scroll-controlled__progress"
                )
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| jump(true)
                ) {"Bottom"}
            }
            ScrollArea(label = "Article", class = "scroll-controlled__area") {
                Publish(into = area)
                column(class = "scroll-controlled__article") {
                    text(class = "scroll-controlled__title") {"How a frame is made"}
                    {(1..=8).map(|_| view! { text {{PARAGRAPH}} }.into_view()).collect::<Vec<_>>()}
                }
            }
        }
    }
}

/// Reads the enclosing scroll area's context and stores it where the toolbar can reach it.
#[component]
fn Publish(into: Slot) -> impl IntoView {
    into.set(ScrollAreaContext::current());
}
