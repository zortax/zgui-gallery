use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_editor::{
    Decoration, EditorConfig, EditorEvent, EditorHandle, EditorProps, GutterMode, KeyFilter,
};

use super::committing::{LINE_HARD, SUMMARY_SOFT};
use super::repo::Repo;

/// Where a message runs past the guides: the summary past 50 characters and past 72, the
/// second line when it is not blank, and any body line past 72.
fn guides(message: &str) -> Vec<Decoration> {
    let mut out = Vec::new();
    let mut start = 0;
    for (n, line) in message.split('\n').enumerate() {
        let byte = |chars: usize| {
            start
                + line
                    .char_indices()
                    .nth(chars)
                    .map_or(line.len(), |(b, _)| b)
        };
        let len = line.chars().count();
        if n == 0 && len > SUMMARY_SOFT {
            out.push(Decoration::background(
                byte(SUMMARY_SOFT)..byte(LINE_HARD.min(len)),
                "gitc-over-soft",
            ));
        }
        if n == 1 && !line.trim().is_empty() {
            out.push(Decoration::line_background(
                start..start + line.len() + 1,
                "gitc-over-blank",
            ));
        }
        if len > LINE_HARD {
            out.push(Decoration::background(
                byte(LINE_HARD)..byte(len),
                "gitc-over-hard",
            ));
        }
        start += line.len() + 1;
    }
    out
}

/// The commit message, in an editor over the repository's draft document.
///
/// Every edit is mirrored into `Repo::message`, which the counter and the hint read, and redraws
/// the guides: characters past the summary's 50 are tinted, characters past 72 on any line are
/// tinted harder, and a ruler stands at column 72. The rulers and the placeholder are overlays
/// sized in the editor's own `ch`, so they line up with the text at any font size.
#[component]
pub fn MessageBox(repo: Repo) -> impl IntoView {
    let handle = RwSignal::new_local(None::<EditorHandle>);
    let config = EditorConfig {
        gutter: GutterMode::None,
        blink: true,
        smooth_scroll: false,
        ..EditorConfig::default()
    };
    // Ctrl+Enter commits; every other key goes to the editor.
    let on_key: KeyFilter = Box::new(move |event, modifiers, _| {
        let enter = matches!(event.key, Key::Named(NamedKey::Enter));
        if enter && modifiers.control() {
            repo.commit();
            return true;
        }
        false
    });
    let on_event = move |event: EditorEvent| {
        if matches!(event, EditorEvent::Edited { .. }) {
            repo.message.set(repo.draft.with_value(|d| d.text()));
        }
    };
    let marks = RenderEffect::new(move |_| {
        let message = repo.message.get();
        if let Some(editor) = handle.get() {
            editor.set_decorations("guides", guides(&message));
        }
    });
    on_cleanup_local(move || drop(marks));
    let empty = move || {
        repo.message
            .with(String::is_empty)
            .then(|| "true".to_owned())
    };
    // The rulers stand at columns of the text, so they move with it when a long line scrolls
    // the editor sideways. The editor reports its offset in device pixels.
    let shift = move || {
        let x = handle
            .get()
            .map_or(0.0, |editor| editor.scroll_state().get().x_px);
        let scale = f64::from(repo.composer.scale()).max(1.0);
        Some(format!("translateX({:.1}px)", -x / scale))
    };

    view! {
        box(node_ref = repo.composer, class = "gitc-message") {
            Editor(
                class = "gitc-message__editor",
                document = repo.draft.get_value(),
                config = config,
                autofocus = false,
                on_key = on_key,
                on_event = Box::new(on_event) as Box<dyn Fn(_)>,
                on_ready = Box::new(move |editor: EditorHandle| handle.set(Some(editor))) as Box<dyn Fn(_)>,
                a11y:label = "Commit message"
            )
            box(class = "gitc-message__ruler gitc-message__ruler--soft", style:transform = shift)
            box(class = "gitc-message__ruler gitc-message__ruler--hard", style:transform = shift)
            column(class = "gitc-message__placeholder", attr:data-on = empty) {
                text {"Summary of the change, in 50 characters or fewer"}
                text {""}
                text {"Why the change is needed, wrapped at 72 characters."}
            }
        }
    }
}
