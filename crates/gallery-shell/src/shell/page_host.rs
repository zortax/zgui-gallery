//! The scrolling area the current page is built in.

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use gallery_kit::nav::{use_nav, use_pages};

/// Builds the page on screen, and only that page. A navigation unmounts the old page and builds
/// the new one, so a page's examples, editors and timers live exactly as long as it is shown.
#[component]
pub(crate) fn PageHost() -> impl IntoView {
    let nav = use_nav();
    let pages = use_pages();
    let port = NodeRef::new();
    let scrolled = {
        RenderEffect::new(move |_| {
            let _ = nav.current();
            port.scroll_to(
                ScrollTarget::Offset(zgui::geom::Point::new(
                    zgui::geom::DevicePx(0.0),
                    zgui::geom::DevicePx(0.0),
                )),
                ScrollBehavior::Instant,
            );
        })
    };
    on_cleanup_local(move || drop(scrolled));

    view! {
        scroll(node_ref = port, class = "page-host") {
            box(class = "page-host__content") {
                for slug in move || vec![nav.current()], key = |slug: &&'static str| *slug {
                    {pages.find(slug).map(|page| (page.render)())}
                }
            }
        }
    }
}
