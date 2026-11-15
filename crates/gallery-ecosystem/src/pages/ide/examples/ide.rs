//! An IDE made of components: a tree, editor tabs over in-memory documents, resizable panes and
//! a terminal panel.

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::editor_pane::EditorPaneProps;
use super::panel::BottomPanelProps;
use super::state::Ide;
use super::tree::FileTreeProps;

const CSS: &str = include_str!("ide.css");

/// The bar along the bottom: branch, problems, caret, language.
#[component]
fn StatusBar(ide: Ide) -> impl IntoView {
    // Line and column, or a dash while no editor is open.
    let caret = move |part: fn(usize, usize) -> usize| {
        move || {
            ide.editor
                .get()
                .map(|editor| {
                    let at = editor.cursor_position().get();
                    part(at.line + 1, at.col + 1).to_string()
                })
                .unwrap_or_else(|| "–".to_owned())
        }
    };
    let saved = move || ide.dirty_count() == 0;
    let unsaved = move || format!("{} unsaved", ide.dirty_count());
    let shown = |on: bool| on.then(|| "true".to_owned());
    // Every language the status bar can name. They share one cell, so the slot is as wide as the
    // longest and the items before it stay put when another file comes up.
    let mut labels: Vec<&'static str> = ide
        .files
        .with_value(|files| files.iter().map(|file| file.label).collect());
    labels.push("Plain text");
    labels.sort_unstable();
    labels.dedup();
    let language = move || {
        ide.active_file()
            .map(|file| file.label)
            .unwrap_or("Plain text")
    };
    view! {
        row(class = "ide-status") {
            row(class = "ide-status__item ide-status__branch") {
                Lucide(icon = lucide::GIT_BRANCH, size = IconSize::Sm)
                text {"main"}
            }
            row(class = "ide-status__item") {
                Lucide(icon = lucide::CIRCLE_X, size = IconSize::Sm)
                text {"0"}
                Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm)
                text {"2"}
            }
            box(class = "ide-status__slot ide-status__saved") {
                text(attr:data-shown = move || shown(saved())) {"All saved"}
                text(attr:data-shown = move || shown(!saved())) {{unsaved}}
            }
            spacer()
            row(class = "ide-status__item ide-status__caret") {
                text {"Ln"}
                text(class = "ide-status__number") {{caret(|line, _| line)}}
                text {"Col"}
                text(class = "ide-status__number") {{caret(|_, col| col)}}
            }
            text(class = "ide-status__item") {"Spaces: 4"}
            text(class = "ide-status__item") {"UTF-8"}
            text(class = "ide-status__item") {"LF"}
            box(class = "ide-status__slot ide-status__language") {
                {labels
                    .into_iter()
                    .map(|label| view! {
                        text(attr:data-shown = move || shown(language() == label)) {{label}}
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}

/// The activity rail at the far left.
#[component]
fn ActivityRail() -> impl IntoView {
    const ITEMS: [(&str, &str); 4] = [
        (lucide::FILES, "Explorer"),
        (lucide::SEARCH, "Search"),
        (lucide::GIT_FORK, "Source control"),
        (lucide::BUG, "Run and debug"),
    ];
    view! {
        column(class = "ide-rail") {
            {ITEMS
                .iter()
                .enumerate()
                .map(|(index, (icon, label))| view! {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Icon,
                        class = "ide-rail__button",
                        attr:data-active = (index == 0).then(|| "true".to_owned()),
                        a11y:label = *label
                    ) {
                        Lucide(icon = *icon)
                    }
                }.into_view())
                .collect::<Vec<_>>()}
            spacer()
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Icon,
                class = "ide-rail__button",
                a11y:label = "Settings"
            ) {
                Lucide(icon = lucide::SETTINGS)
            }
        }
    }
}

#[component]
pub fn IdeBlock() -> impl IntoView {
    install_stylesheet("example-ide", CSS);
    let ide = Ide::new();

    view! {
        column(class = "ide") {
            row(class = "ide-titlebar") {
                Lucide(icon = lucide::FOLDER_GIT_2, size = IconSize::Sm)
                text(class = "ide-titlebar__project") {"calc"}
                Badge(variant = BadgeVariant::Outline) {"main"}
                spacer()
                Kbd {"Ctrl+S"}
                text(class = "ide-titlebar__hint") {"saves"}
                Button(
                    size = ButtonSize::Sm,
                    class = "ide-run",
                    on:click = move |_| ide.run("cargo run")
                ) {
                    Lucide(icon = lucide::PLAY, size = IconSize::Sm)
                    "Run"
                }
            }
            row(class = "ide-body") {
                ActivityRail()
                ResizablePanelGroup(
                    direction = Orientation::Horizontal,
                    class = "ide-panes",
                    label = "Workspace"
                ) {
                    ResizablePanel(
                        default_size = 25.0,
                        min_size = 14.0,
                        max_size = 40.0,
                        label = "Explorer"
                    ) {
                        FileTree(ide = ide)
                    }
                    ResizableHandle()
                    ResizablePanel(default_size = 75.0, min_size = 40.0, label = "Editor") {
                        ResizablePanelGroup(
                            direction = Orientation::Vertical,
                            class = "ide-panes",
                            label = "Editor and panel"
                        ) {
                            ResizablePanel(default_size = 64.0, min_size = 25.0, label = "Editor") {
                                EditorPane(ide = ide)
                            }
                            ResizableHandle()
                            ResizablePanel(default_size = 36.0, min_size = 15.0, label = "Panel") {
                                BottomPanel(ide = ide)
                            }
                        }
                    }
                }
            }
            StatusBar(ide = ide)
        }
    }
}
