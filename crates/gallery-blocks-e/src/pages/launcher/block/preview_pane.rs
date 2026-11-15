use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::answer_preview::AnswerPreviewProps;
use super::app_preview::AppPreviewProps;
use super::clip_preview::ClipPreviewProps;
use super::command_preview::CommandPreviewProps;
use super::emoji_preview::EmojiPreviewProps;
use super::file_preview::FilePreviewProps;
use super::link_preview::LinkPreviewProps;
use super::state::{Current, Runner};

/// The pane beside the results, of one fixed width, with the details of whatever is
/// selected.
///
/// There is one preview per kind of thing, all mounted in one cell; the one for the current
/// item fades in over the last. Each keeps showing what it showed while it fades out.
#[component]
pub fn PreviewPane(runner: Runner) -> impl IntoView {
    let nothing = move || Some((runner.current.get() == Current::Nothing).to_string());

    view! {
        box(
            class = "launcher-preview",
            a11y:role = {Role::Region},
            a11y:label = "Preview",
            on:pointer_down = |ev| ev.prevent_default()
        ) {
            AppPreview(runner = runner)
            CommandPreview(runner = runner)
            FilePreview(runner = runner)
            LinkPreview(runner = runner)
            AnswerPreview(runner = runner)
            EmojiPreview(runner = runner)
            ClipPreview(runner = runner)
            column(class = "launcher-pv launcher-pv--empty", attr:data-shown = nothing) {
                Lucide(icon = lucide::SCAN_SEARCH)
                text {"Nothing selected"}
            }
        }
    }
}
