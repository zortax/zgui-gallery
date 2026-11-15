//! The editor area: the open tabs, the path of the active file, and one editor.

use gallery_kit::code::languages;
use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{EditorEvent, EditorHandle, EditorProps, KeyFilter};
use zgui_ui::prelude::*;

use super::state::Ide;
use super::workspace::icon_for;

/// One tab of the strip.
#[component]
fn EditorTab(ide: Ide, path: &'static str) -> impl IntoView {
    let name = path.rsplit('/').next().unwrap_or(path);
    view! {
        row(
            class = "ide-tab",
            attr:data-active = move || (ide.active.get() == Some(path)).then(|| "true".to_owned()),
            attr:data-kind = path.rsplit('.').next().map(str::to_owned),
            on:click = move |_| ide.active.set(Some(path))
        ) {
            Lucide(icon = icon_for(path), size = IconSize::Sm, class = "ide-file-icon")
            text(class = "ide-tab__name") {{name}}
            // A dot while the file has unsaved changes; the close button on hover.
            box(
                class = "ide-tab__end",
                attr:data-dirty = move || ide.is_dirty(path).then(|| "true".to_owned())
            ) {
                box(class = "ide-dot") {}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "ide-tab__close",
                    a11y:label = format!("Close {name}"),
                    on:click = move |event: &mut EventCx<'_, events::Click>| {
                        event.stop_propagation();
                        ide.close(path);
                    }
                ) {
                    Lucide(icon = lucide::X, size = IconSize::Sm)
                }
            }
        }
    }
}

/// The editor of the active file. A new file remounts it over that file's `Document`, which
/// keeps the file's text and history while its tab is closed.
#[component]
fn ActiveEditor(ide: Ide, path: Option<&'static str>) -> impl IntoView {
    let Some(file) = path.and_then(|path| ide.file(path)) else {
        return AnyView::new(view! {
            column(class = "ide-empty") {
                Lucide(icon = lucide::FILE_CODE, size = IconSize::Lg)
                text {"Open a file from the explorer."}
            }
        });
    };
    // Ctrl+S saves; every other key goes to the editor.
    let on_key: KeyFilter = Box::new(move |event, modifiers, _| {
        let save = matches!(&event.key_without_modifiers, Key::Character(c) if c == "s");
        if modifiers.control() && save {
            ide.save_active();
            return true;
        }
        false
    });
    let on_event = move |event: EditorEvent| {
        if matches!(event, EditorEvent::Edited { .. }) {
            ide.edits.update(|n| *n += 1);
        }
    };
    on_cleanup_local(move || ide.editor.set(None));
    AnyView::new(view! {
        Editor(
            class = "ide-editor",
            document = file.document,
            language = file.language,
            registry = languages(),
            autofocus = false,
            on_key = on_key,
            on_event = Box::new(on_event) as Box<dyn Fn(_)>,
            on_ready = Box::new(move |editor: EditorHandle| {
                // A problem opened in another file: put the caret on its line.
                if let Some(line) = ide.goto.get_untracked() {
                    ide.goto.set(None);
                    Ide::reveal(&editor, line);
                }
                ide.editor.set(Some(editor));
            }) as Box<dyn Fn(_)>
        )
    })
}

/// The tab strip, the breadcrumb and the editor.
#[component]
pub fn EditorPane(ide: Ide) -> impl IntoView {
    let crumbs = move || {
        ide.active
            .get()
            .map(|path| format!("calc / {}", path.replace('/', " / ")))
            .unwrap_or_default()
    };
    view! {
        column(class = "ide-editor-pane") {
            row(class = "ide-tabs", a11y:role = Role::TabList) {
                for path in move || ide.open.get(), key = |path: &&'static str| *path {
                    EditorTab(ide = ide, path = path)
                }
            }
            row(class = "ide-crumbs") {
                text {{crumbs}}
            }
            box(class = "ide-editor-host") {
                // Another file builds a new editor over that file's document.
                {{move || {
                    let path = ide.active.get();
                    view! { ActiveEditor(ide = ide, path = path) }
                }}}
            }
        }
    }
}
