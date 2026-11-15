use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::client::Client;
use super::data::State;
use super::row_facts::RowFacts;

/// The row's own pause and resume button. Pause, resume, retry and done share one slot, and
/// only the one that applies shows, so the button never changes size.
#[component]
pub fn RowToggle(
    client: Client,
    id: u32,
    facts: Memo<Option<RowFacts>>,
    /// A finished plain download has nothing left to resume.
    http: bool,
) -> impl IntoView {
    let mode = move || {
        facts.with(|f| {
            f.as_ref().map(|f| match f.state {
                state if state.running() => "pause",
                State::Error => "retry",
                State::Completed if http => "done",
                _ => "resume",
            })
        })
    };
    let label = move || match mode() {
        Some("pause") => "Pause",
        Some("retry") => "Retry",
        Some("done") => "Finished",
        _ => "Resume",
    };

    view! {
        control(
            class = "xfer-col xfer-toggle",
            attr:data-column = "toggle",
            attr:data-mode = move || mode().map(str::to_owned),
            tabindex = Focus::Programmatic,
            a11y:role = {Role::Button},
            a11y:label = label,
            a11y:disabled = move || mode() == Some("done"),
            on:click:stop = move |_| {
                if mode() != Some("done") {
                    client.toggle(id);
                }
            }
        ) {
            stack(class = "xfer-toggle__icons") {
                Lucide(icon = lucide::PAUSE, size = IconSize::Sm, class = "xfer-toggle__pause")
                Lucide(icon = lucide::PLAY, size = IconSize::Sm, class = "xfer-toggle__resume")
                Lucide(icon = lucide::ROTATE_CW, size = IconSize::Sm, class = "xfer-toggle__retry")
                Lucide(icon = lucide::CHECK, size = IconSize::Sm, class = "xfer-toggle__done")
            }
        }
    }
}
