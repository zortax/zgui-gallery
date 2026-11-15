use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const ROWS: usize = 40;

#[component]
pub fn ScrollContainers() -> impl IntoView {
    install_stylesheet("example-layout-overflow", include_str!("overflow.css"));
    let port = NodeRef::new();
    // Where the list is scrolled to, as a signal.
    let scroll = port.observe_scroll();
    let target = (0..ROWS).map(|_| NodeRef::new()).collect::<Vec<_>>();
    let last = target[ROWS - 1];
    let middle = target[ROWS / 2];

    view! {
        row(class = "overflow") {
            column(class = "overflow__case") {
                text(class = "overflow__title") {"overflow: visible"}
                box(class = "overflow__box overflow--visible") {
                    box(class = "overflow__big") {"Content larger than its box spills out."}
                }
            }
            column(class = "overflow__case") {
                text(class = "overflow__title") {"overflow: hidden"}
                box(class = "overflow__box overflow--hidden") {
                    box(class = "overflow__big") {"Content larger than its box is clipped."}
                }
            }
            column(class = "overflow__case overflow__case--wide") {
                text(class = "overflow__title") {"scroll, with a sticky header"}
                // A scroll container needs a bounded height; `scroll` is `overflow: auto`.
                scroll(class = "overflow__list", node_ref = port) {
                    text(class = "overflow__sticky") {
                        {move || {
                            let at = scroll.get();
                            let max = (at.content_size.height.0 - at.scrollport.height.0).max(1.0);
                            let percent = (at.offset.y.0 / max * 100.0).clamp(0.0, 100.0);
                            format!("{percent:.0}% scrolled")
                        }}
                    }
                    {target
                        .iter()
                        .enumerate()
                        .map(|(index, node)| view! {
                            text(class = "overflow__row", node_ref = *node) {
                                {format!("Row {}", index + 1)}
                            }
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
                row(class = "doc-row") {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = move |_| {
                            middle.scroll_to(ScrollTarget::IntoViewCenter, ScrollBehavior::Smooth);
                        }
                    ) {"Middle"}
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = move |_| {
                            last.scroll_to(ScrollTarget::IntoViewEnd, ScrollBehavior::Smooth);
                        }
                    ) {"Last row"}
                }
            }
        }
    }
}
