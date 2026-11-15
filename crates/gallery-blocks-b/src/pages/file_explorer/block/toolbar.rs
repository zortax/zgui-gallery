use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::files::{Files, Layout};
use super::path_breadcrumb::PathBreadcrumbProps;

/// Back, forward and up; where we are; a search over the open folder; grid or list.
#[component]
pub fn Toolbar(files: Files) -> impl IntoView {
    // The toggle group speaks in strings and the explorer keeps an enum, so the group is
    // controlled: it shows what `layout` says, and pressing the active item changes nothing.
    let layout = Binding::controlled(
        Signal::derive_local(move || {
            let key = match files.layout.get() {
                Layout::Grid => "grid",
                Layout::List => "list",
            };
            vec![key.to_owned()]
        }),
        move |value: Vec<String>| match value.first().map(String::as_str) {
            Some("grid") => files.layout.set(Layout::Grid),
            Some("list") => files.layout.set(Layout::List),
            _ => {}
        },
    );
    let at_root = move || {
        files
            .entry(files.current.get())
            .is_none_or(|e| e.parent.is_none())
    };

    view! {
        row(class = "explorer-toolbar") {
            ButtonGroup {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    disabled = Signal::derive_local(move || !files.can_go(-1)),
                    a11y:label = "Back",
                    on:click = move |_| files.step(-1)
                ) {
                    Lucide(icon = lucide::ARROW_LEFT)
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    disabled = Signal::derive_local(move || !files.can_go(1)),
                    a11y:label = "Forward",
                    on:click = move |_| files.step(1)
                ) {
                    Lucide(icon = lucide::ARROW_RIGHT)
                }
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                disabled = Signal::derive_local(at_root),
                a11y:label = "Up one folder",
                on:click = move |_| files.up()
            ) {
                Lucide(icon = lucide::ARROW_UP)
            }
            PathBreadcrumb(files = files)
            spacer()
            InputGroup(class = "explorer-toolbar__search") {
                InputGroupAddon { Lucide(icon = lucide::SEARCH) }
                InputGroupInput(
                    value = files.query,
                    placeholder = "Search this folder",
                    a11y:label = "Search this folder"
                )
            }
            ToggleGroup(
                value = layout,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Layout"
            ) {
                ToggleGroupItem(value = "grid", label = "Grid") {
                    Lucide(icon = lucide::LAYOUT_GRID)
                }
                ToggleGroupItem(value = "list", label = "List") {
                    Lucide(icon = lucide::LIST)
                }
            }
        }
    }
}
