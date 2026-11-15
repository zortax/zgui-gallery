use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const SENTENCE: &str = "Typography decides whether a reader notices the words or the layout.";
const PATH: &str = "bernoulli_numbers_final_revision_approved_by_ada_lovelace.rs";

#[component]
pub fn WrappingModes() -> impl IntoView {
    install_stylesheet("example-typography-wrapping", include_str!("wrapping.css"));
    let width = RwSignal::new_local(260.0);
    let box_width = move || Some(format!("{}px", width.get()));

    view! {
        column(class = "wrapping") {
            row(class = "wrapping__control") {
                text {"Width"}
                Slider(value = width, min = 120.0, max = 460.0, label = "Box width")
                text(class = "wrapping__px") {{move || format!("{:.0}px", width.get())}}
            }
            box(class = "wrapping__grid", var:--box-width = box_width) {
                Mode(
                    title = "normal",
                    note = "Breaks between words.",
                    class = "wrap-normal",
                    content = SENTENCE
                )
                Mode(
                    title = "nowrap + ellipsis",
                    note = "One line, cut at the edge with a mark.",
                    class = "wrap-ellipsis",
                    content = SENTENCE
                )
                Mode(
                    title = "overflow-wrap: anywhere",
                    note = "A long word may break when it would overflow.",
                    class = "wrap-anywhere",
                    content = PATH
                )
                Mode(
                    title = "normal, long word",
                    note = "Without it, the word overflows its box.",
                    class = "wrap-overflow",
                    content = PATH
                )
            }
        }
    }
}

#[component]
fn Mode(
    title: &'static str,
    note: &'static str,
    class: &'static str,
    content: &'static str,
) -> impl IntoView {
    view! {
        column(class = "wrapping__mode") {
            text(class = "wrapping__title") {{title}}
            box(class = "wrapping__box", class = class) {{content}}
            text(class = "wrapping__note") {{note}}
        }
    }
}
