//! The command palette: every page, theme and action, searchable from anywhere with Ctrl+K.

use zgui::prelude::*;
use zgui::reactive::{LocalStorage, UnsyncCallback};
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_tokens::ColorScheme;

use gallery_kit::nav::{Section, use_nav, use_pages};
use gallery_kit::theme::{THEMES, use_theme_state};

/// Whether the palette is open.
#[derive(Copy, Clone)]
pub(crate) struct Palette {
    pub(crate) open: RwSignal<bool, LocalStorage>,
}

impl Palette {
    pub(crate) fn new() -> Self {
        Self {
            open: RwSignal::new_local(false),
        }
    }
}

/// The palette state from the shell.
pub(crate) fn use_palette() -> Palette {
    use_local_context::<Palette>().expect("the shell provides the palette")
}

/// The palette dialog.
#[component]
pub(crate) fn PaletteDialog() -> impl IntoView {
    let palette = use_palette();
    view! {
        CommandDialog(open = palette.open, title = "Search the gallery") {
            PaletteBody()
        }
    }
}

/// The input and the results, rebuilt each time the dialog opens.
#[component]
fn PaletteBody() -> impl IntoView {
    let palette = use_palette();
    let nav = use_nav();
    let pages = use_pages();
    let theme = use_theme_state();
    let close = move || palette.open.set(false);

    let page_groups = Section::ALL
        .iter()
        .map(|section| {
            let items = pages
                .in_section(*section)
                .map(|page| {
                    let keywords =
                        format!("{} {} {}", page.title, page.group, page.keywords.join(" "));
                    view! {
                        CommandItem(
                            value = page.slug,
                            text = keywords,
                            on_select = UnsyncCallback::new(move |()| {
                                nav.navigate(page.slug);
                                close();
                            })
                        ) {
                            text(class = "palette__title") {{page.title}}
                            text(class = "palette__hint") {{page.group}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>();
            view! { CommandGroup(label = section.label()) {{items}} }.into_view()
        })
        .collect::<Vec<_>>();

    let theme_items = THEMES
        .iter()
        .map(|entry| {
            view! {
                CommandItem(
                    value = format!("theme:{}", entry.id),
                    text = format!("Theme {} {}", entry.name, entry.tags.join(" ")),
                    on_select = UnsyncCallback::new(move |()| {
                        theme.theme.set(entry);
                        close();
                    })
                ) {
                    text(class = "palette__title") {{format!("Theme: {}", entry.name)}}
                    text(class = "palette__hint") {{entry.tags.join(", ")}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    let scheme_items = [
        ("Light scheme", "scheme:light", ColorScheme::Light),
        ("Dark scheme", "scheme:dark", ColorScheme::Dark),
        (
            "Follow the desktop scheme",
            "scheme:system",
            ColorScheme::System,
        ),
    ]
    .into_iter()
    .map(move |(label, value, scheme)| {
        view! {
            CommandItem(
                value = value,
                text = label,
                on_select = UnsyncCallback::new(move |()| {
                    theme.scheme.set(scheme);
                    close();
                })
            ) {
                text(class = "palette__title") {{label}}
            }
        }
        .into_view()
    })
    .collect::<Vec<_>>();

    view! {
        CommandInput(placeholder = "Search pages, components, themes…", label = "Search")
        CommandList(label = "Results") {
            {page_groups}
            CommandSeparator()
            CommandGroup(label = "Themes") {{theme_items}}
            CommandGroup(label = "Appearance") {{scheme_items}}
            CommandEmpty {"No results."}
        }
    }
}
