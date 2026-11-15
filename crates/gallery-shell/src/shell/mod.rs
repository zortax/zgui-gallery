//! The window around the pages: the frame, the title bar, the navigation, the page host, the
//! table of contents and the command palette.

mod frame;
mod nav_sidebar;
mod page_host;
mod palette;
mod scheme_menu;
mod shortcuts;
mod theme_picker;
mod title_bar;
mod window_controls;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use gallery_kit::docs::{TocProps, provide_toc_slot, use_toc};
use gallery_kit::nav::{Nav, Pages};
use gallery_kit::theme::{GalleryThemeProviderProps, THEMES, ThemeState, theme_by_id};

use crate::persist::Startup;

use frame::FrameProps;
use nav_sidebar::NavSidebarProps;
use page_host::PageHostProps;
use palette::{Palette, PaletteDialogProps};
use shortcuts::ShortcutsProps;
use title_bar::TitleBarProps;

/// The whole gallery: everything inside the window.
#[component]
pub fn Gallery(
    /// What to open with.
    startup: Startup,
    /// Every page, in sidebar order. See [`order`](crate::order).
    pages: std::rc::Rc<[gallery_kit::nav::PageEntry]>,
) -> impl IntoView {
    let pages = Pages(pages);
    let first = pages
        .find(&startup.page)
        .or_else(|| pages.0.first().copied())
        .map_or("introduction", |page| page.slug);
    let theme = theme_by_id(&startup.theme).unwrap_or(&THEMES[0]);
    let state = ThemeState::new(theme, startup.scheme);
    let nav = Nav::new(first);
    provide_local_context(pages);
    provide_local_context(nav);
    provide_toc_slot();
    let toc = use_toc();
    let toc_empty = move || toc.with(Vec::is_empty).then(|| "true".to_owned());
    let palette = Palette::new();
    provide_local_context(palette);
    let sidebar_open = title_bar::SidebarOpen(RwSignal::new_local(true));
    provide_local_context(sidebar_open);

    if startup.remember {
        let remembering = RenderEffect::new(move |_| {
            crate::persist::save(nav.current(), state.theme.get().id, state.scheme.get());
        });
        on_cleanup_local(move || drop(remembering));
    }

    view! {
        GalleryThemeProvider(state = state) {
            TooltipProvider {
                Toaster(corner = ToastCorner::BottomRight) {
                    Frame {
                        TitleBar()
                        SidebarProvider(class = "shell", open = sidebar_open.0, collapse = SidebarCollapse::Offcanvas) {
                            NavSidebar()
                            SidebarInset(class = "shell__inset") {
                                PageHost()
                                box(class = "shell__toc", attr:data-empty = toc_empty) { Toc() }
                            }
                        }
                    }
                    PaletteDialog()
                    Shortcuts()
                }
            }
        }
    }
}
