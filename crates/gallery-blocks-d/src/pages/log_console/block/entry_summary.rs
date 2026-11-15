use zgui::prelude::*;
use zgui::{component, view};

use super::console::Console;
use super::fields::full_time;
use super::level_chip::LevelChipProps;

/// The selected line as a reader wants it: level, source and process, the exact time, and the
/// whole message, wrapped.
///
/// A long message can outgrow the pane, so the summary scrolls; its gutter is always reserved,
/// so a long message and a short one lay out at the same width.
#[component]
pub fn EntrySummary(console: Console) -> impl IntoView {
    view! {
        scroll(class = "logcon-summary") {{
            move || console.selected_line().map(|line| {
                let source = line.source();
                let who = match line.pid {
                    0 => source.name.to_owned(),
                    pid => format!("{}[{pid}]", source.name),
                };
                view! {
                    column(class = "logcon-summary__inner") {
                        row(class = "logcon-summary__who") {
                            LevelChip(level = line.level)
                            text(class = "logcon-summary__source") {{who}}
                        }
                        text(class = "logcon-summary__time") {{full_time(&line)}}
                        box(class = "logcon-summary__message") {{line.message.clone()}}
                        text(class = "logcon-summary__unit") {{source.unit_name()}}
                    }
                }
                .into_view()
            })
        }}
    }
}
