use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{PROJECTS, SECTIONS};
use super::shell::Location;

/// A search field in the top bar that opens a command palette.
///
/// The field is a button dressed as an input: typing happens in the palette, which can search
/// projects, jump to a section or run an action.
#[component]
pub fn Search() -> impl IntoView {
    let open = RwSignal::new_local(false);

    view! {
        control(
            class = "appshell-search",
            tabindex = Focus::Sequential,
            a11y:role = Role::Button,
            a11y:label = "Search",
            on:click = move |_| open.set(true)
        ) {
            Lucide(icon = lucide::SEARCH, size = IconSize::Sm)
            text(class = "appshell-search__placeholder") {"Search…"}
        }
        CommandDialog(
            open = open,
            title = "Search",
            dismiss_control = false,
            class = "appshell-palette"
        ) {
            Palette(open = open)
        }
    }
}

/// The palette's field and results, rebuilt each time the dialog opens.
#[component]
fn Palette(open: RwSignal<bool, zgui::reactive::LocalStorage>) -> impl IntoView {
    let location = Location::current();
    let go_project = move |id: &'static str| {
        UnsyncCallback::new(move |()| {
            location.project.set(id.to_owned());
            location.page.set("project".to_owned());
            open.set(false);
        })
    };
    let go_section = move |id: &'static str| {
        UnsyncCallback::new(move |()| {
            location.section.set(id.to_owned());
            open.set(false);
        })
    };
    let close = UnsyncCallback::new(move |()| open.set(false));

    view! {
        CommandInput(placeholder = "Search projects, pages and actions…")
        CommandList {
            CommandGroup(label = "Projects") {
                {PROJECTS
                    .iter()
                    .map(|project| {
                        view! {
                            CommandItem(
                                value = format!("project-{}", project.id),
                                text = project.name,
                                on_select = go_project(project.id)
                            ) {
                                Lucide(icon = lucide::FOLDER, size = IconSize::Sm)
                                text {{project.name}}
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            CommandSeparator()
            CommandGroup(label = "Go to") {
                {SECTIONS
                    .iter()
                    .map(|(id, label)| {
                        view! {
                            CommandItem(
                                value = format!("section-{id}"),
                                text = *label,
                                on_select = go_section(id)
                            ) {
                                Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
                                text {{*label}}
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            CommandSeparator()
            CommandGroup(label = "Actions") {
                CommandItem(value = "new-project", text = "New project", on_select = close) {
                    Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                    text {"New project"}
                    CommandShortcut {"Ctrl N"}
                }
                CommandItem(value = "invite", text = "Invite teammates", on_select = close) {
                    Lucide(icon = lucide::USER_PLUS, size = IconSize::Sm)
                    text {"Invite teammates"}
                }
            }
            CommandEmpty {"No results found."}
        }
    }
}
