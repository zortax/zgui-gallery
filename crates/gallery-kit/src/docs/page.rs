//! The frame every documentation page is written in.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use crate::docs::toc::TocRegistry;

/// The name the docs sheet is installed under.
const SHEET: &str = "gallery-docs";

/// Installs the sheet the docs components are drawn with. The page frame calls it.
pub fn install_docs_sheet() {
    install_stylesheet(SHEET, include_str!("docs.css"));
}

/// One documentation page: a breadcrumb, the title, the lead paragraph and the sections.
///
/// The page provides the table-of-contents registry its [`Section`](crate::docs::Section)s
/// write to. The gallery shell reads it for the rail beside the page.
#[component]
pub fn DocPage(
    /// The heading.
    #[prop(into)]
    title: String,
    /// The lead paragraph under the heading.
    #[prop(into)]
    lead: String,
    /// The breadcrumb trail above the heading, outermost first.
    #[prop(optional)]
    trail: Vec<&'static str>,
    /// The crates the page is about, shown as badges.
    #[prop(optional)]
    crates: Vec<&'static str>,
    /// Whether the page uses the full width of the content area, for blocks and tools.
    #[prop(default = false)]
    wide: bool,
    /// The sections.
    children: Children,
) -> impl IntoView {
    install_docs_sheet();
    TocRegistry::provide();
    let current = title.clone();
    let trail_view = (!trail.is_empty()).then(move || {
        view! {
            Breadcrumb(class = "doc-page__trail") {
                BreadcrumbList {
                    {trail
                        .into_iter()
                        .map(|step| {
                            view! {
                                BreadcrumbItem { text(class = "doc-page__crumb") {{step}} }
                                BreadcrumbSeparator()
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                    BreadcrumbItem { BreadcrumbPage {{current}} }
                }
            }
        }
        .into_view()
    });
    let crate_badges = (!crates.is_empty()).then(move || {
        view! {
            row(class = "doc-page__crates") {
                {crates
                    .into_iter()
                    .map(|name| view! { Badge(variant = BadgeVariant::Secondary) {{name}} }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
        .into_view()
    });

    view! {
        column(class = "doc-page", attr:data-wide = move || wide.then(|| "true".to_owned())) {
            column(class = "doc-page__header") {
                {trail_view}
                text(class = "doc-page__title") {{title}}
                text(class = "doc-page__lead") {{lead}}
                {crate_badges}
            }
            {children.into_view_once()}
        }
    }
}
