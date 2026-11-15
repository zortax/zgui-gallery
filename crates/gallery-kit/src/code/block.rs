//! A read-only, highlighted code view.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{EditorConfig, GutterMode};
use zgui_ui::prelude::*;

use crate::code::copy::CopyButtonProps;
use crate::code::lang::Lang;
use crate::code::registry::languages;

/// The name the code sheet is installed under.
const SHEET: &str = "gallery-code";

/// Shows `code` read-only, highlighted as `lang`, with a copy button.
///
/// The text selects and copies like any editor: drag, double-press, <kbd>Ctrl</kbd>+<kbd>A</kbd>
/// and <kbd>Ctrl</kbd>+<kbd>C</kbd>. The block is exactly as tall as its text up to `max_lines`.
/// A longer text gets a block `max_lines` tall, and the editor scrolls it.
#[component]
pub fn CodeBlock(
    /// The text.
    #[prop(into)]
    code: String,
    /// How to highlight it.
    #[prop(default = Lang::Rust)]
    lang: Lang,
    /// A file name or caption shown in the header. Without one the block has no header and the
    /// copy button floats in its corner.
    #[prop(into, optional)]
    title: Option<String>,
    /// Whether the gutter shows line numbers.
    #[prop(default = false)]
    line_numbers: bool,
    /// The most lines shown before the block scrolls.
    #[prop(default = 28)]
    max_lines: usize,
    /// Whether the block shows its own copy button. Off where the surrounding panel has one.
    #[prop(default = true)]
    copy: bool,
    /// Whether the block draws its own border and corners. Off where it fills a framed panel.
    #[prop(default = true)]
    framed: bool,
    /// Classes merged after the block's own.
    #[prop(into, optional)]
    class: Classes,
) -> impl IntoView {
    install_stylesheet(SHEET, include_str!("code.css"));
    let code = code.trim_end_matches('\n').to_owned();
    let lines = code.lines().count().max(1);
    let scrolls = lines > max_lines;
    let config = EditorConfig {
        gutter: if line_numbers {
            GutterMode::Absolute
        } else {
            GutterMode::None
        },
        scrollbar: true,
        blink: false,
        smooth_scroll: true,
        copy_on_select: true,
        // A short text is drawn whole, and the editor is as tall as its lines. A long one fills a
        // block of `max_lines` and scrolls in the editor.
        line_window: (!scrolls).then_some(0..lines),
        edit: zgui_editor::EditOptions {
            read_only: true,
            ..zgui_editor::EditOptions::default()
        },
        ..EditorConfig::default()
    };
    let language = lang.registry_name().map(str::to_owned);
    let copy_source = Signal::stored_local(code.clone());
    let header = title.map(|title| {
        view! {
            row(class = "code-block__header") {
                text(class = "code-block__title") {{title}}
                Badge(variant = BadgeVariant::Outline, class = "code-block__lang") {{lang.label()}}
                CopyButton(text = copy_source, label = "Copy code")
            }
        }
        .into_view()
    });
    let floating = (copy && header.is_none()).then(|| {
        view! {
            box(class = "code-block__float") {
                CopyButton(text = copy_source, label = "Copy code")
            }
        }
        .into_view()
    });

    view! {
        column(class = "code-block", attr:data-scrolls = move || scrolls.then(|| "true".to_owned()), attr:data-framed = move || (!framed).then(|| "false".to_owned()), class = class) {
            {header}
            box(
                class = "code-block__body",
                style:height = move || scrolls.then(|| format!("calc({max_lines} * var(--gallery-code-line) + 2 * var(--zui-space-md))"))
            ) {
                zgui_editor::Editor(
                    class = "code-block__editor",
                    text = code,
                    language = language.unwrap_or_default(),
                    registry = languages(),
                    config = config,
                    autofocus = false
                )
            }
            {floating}
        }
    }
}
