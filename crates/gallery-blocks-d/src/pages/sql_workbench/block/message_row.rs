use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::runner::{Level, Message};
use super::workbench::Workbench;

/// One line of output: when, how it went, the server's words, a hint, and for an error the
/// place in the console it points at, which a press goes to.
#[component]
pub fn MessageRow(bench: Workbench, message: Message) -> impl IntoView {
    let (icon, level) = match message.level {
        Level::Info => (lucide::INFO, "info"),
        Level::Success => (lucide::CIRCLE_CHECK, "success"),
        Level::Warning => (lucide::TRIANGLE_ALERT, "warning"),
        Level::Error => (lucide::CIRCLE_X, "error"),
    };
    let place = message.place.map(|place| {
        let label = format!("Ln {}, Col {}", place.line + 1, place.col + 1);
        view! {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Xs,
                class = "sqlw-msg__place",
                a11y:label = format!("Go to line {}, column {}", place.line + 1, place.col + 1),
                on:click = move |_| bench.go_to(place.tab, place.start)
            ) {
                Lucide(icon = lucide::CORNER_DOWN_RIGHT, size = IconSize::Sm)
                text {{label}}
            }
        }
        .into_view()
    });

    view! {
        row(class = "sqlw-msg", attr:data-level = level) {
            text(class = "sqlw-msg__at") {{message.at.clone()}}
            box(class = "sqlw-msg__icon") { Lucide(icon = icon, size = IconSize::Sm) }
            column(class = "sqlw-msg__body") {
                text(class = "sqlw-msg__text") {{message.text.clone()}}
                {message.hint.clone().map(|hint| view! { text(class = "sqlw-msg__hint") {{hint}} }.into_view())}
            }
            {place}
        }
    }
}
