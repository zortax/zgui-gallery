use gallery_kit::code::languages;
use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{EditOptions, EditorConfig, EditorProps, GutterMode};
use zgui_ui::prelude::*;

use crate::samples::CI_YAML;

const CSS: &str = include_str!("viewer.css");

#[component]
pub fn EditorViewer() -> impl IntoView {
    install_stylesheet("example-editor-viewer", CSS);
    let clipboard = use_clipboard();
    // Read-only: the text selects and copies, but no key changes it, and the caret does not blink.
    let config = EditorConfig {
        gutter: GutterMode::Absolute,
        blink: false,
        edit: EditOptions {
            read_only: true,
            ..EditOptions::default()
        },
        ..EditorConfig::default()
    };

    view! {
        column(class = "editor-viewer") {
            row(class = "editor-viewer__header") {
                Lucide(icon = lucide::FILE_CODE)
                text(class = "editor-viewer__path") {".github/workflows/ci.yaml"}
                Badge(variant = BadgeVariant::Outline) {"read-only"}
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    on:click = move |_| clipboard.set_text(ClipboardKind::Standard, CI_YAML)
                ) {
                    Lucide(icon = lucide::COPY)
                    "Copy"
                }
            }
            Editor(
                class = "editor-viewer__editor",
                text = CI_YAML,
                config = config,
                language = "yaml",
                registry = languages(),
                autofocus = false
            )
        }
    }
}
