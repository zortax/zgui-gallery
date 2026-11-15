use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::apps::App;
use super::desktop::Desktop;
use super::file_tile::FileTileProps;
use super::files_sidebar::FilesSidebarProps;
use super::icons::IconKind;
use super::places::{Item, Kind, Place};

/// Files: the places on the left, and the folder's contents as a grid of icons. A press
/// selects an icon, a double-click opens a folder, Back goes up. The Desktop place lists the
/// desktop's own icons, folders made from its menu included.
#[component]
pub fn FilesApp(desktop: Desktop) -> impl IntoView {
    let window = desktop.window(App::Files);
    let place = desktop.place;
    let selected = RwSignal::new_local(None::<String>);
    let title = RenderEffect::new(move |_| {
        window.title.set(place.get().name().to_owned());
        selected.set(None);
    });
    on_cleanup_local(move || drop(title));

    let entries = move || -> Vec<Item> {
        let current = place.get();
        let mut items: Vec<Item> = current.entries().iter().map(Item::from).collect();
        if current == Place::Desktop {
            desktop.icons.list.with(|list| {
                let folders = list.iter().filter(|icon| icon.kind == IconKind::Folder);
                items.extend(folders.map(|icon| Item {
                    name: icon.name.clone(),
                    kind: Kind::Folder,
                    opens: None,
                }));
            });
        }
        items
    };
    let status = move || match selected.get() {
        Some(name) => format!("“{name}” selected"),
        None => match entries().len() {
            1 => "1 item".to_owned(),
            n => format!("{n} items"),
        },
    };
    let up = move || place.get().parent();

    view! {
        row(class = "de-files") {
            FilesSidebar(desktop = desktop)
            column(class = "de-files__main") {
                row(class = "de-files__toolbar") {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        disabled = Signal::derive_local(move || up().is_none()),
                        class = "de-files__back",
                        a11y:label = "Back",
                        on:click = move |_| {
                            if let Some(parent) = up() {
                                place.set(parent);
                            }
                        }
                    ) {
                        Lucide(icon = lucide::CHEVRON_LEFT, size = IconSize::Sm)
                    }
                    row(class = "de-files__path") {
                        Lucide(icon = Signal::derive_local(move || place.get().icon()), size = IconSize::Sm)
                        text {{move || place.get().path()}}
                    }
                }
                scroll(class = "de-files__scroll") {
                    box(class = "de-files__grid", on:pointer_down = move |_| selected.set(None)) {
                        for item in move || entries(), key = |item: &Item| item.name.clone() {
                            FileTile(item = item, selected = selected, place = place)
                        }
                    }
                }
                row(class = "de-files__status") { text {{status}} }
            }
        }
    }
}
