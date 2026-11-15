//! Headed parts of a page.

use zgui::prelude::*;
use zgui::{component, view};

use crate::docs::toc::TocRegistry;

/// A part of a page with a heading that the table of contents lists.
#[component]
pub fn Section(
    /// The heading.
    #[prop(into)]
    title: String,
    /// A paragraph under the heading.
    #[prop(into, optional)]
    description: Option<String>,
    /// What the part holds.
    children: Children,
) -> impl IntoView {
    let heading = NodeRef::new();
    TocRegistry::register(title.clone(), heading, false);
    let description = description
        .map(|text| view! { text(class = "doc-section__description") {{text}} }.into_view());

    view! {
        column(class = "doc-section") {
            text(node_ref = heading, class = "doc-section__title", a11y:role = {Role::Heading}) {{title}}
            {description}
            column(class = "doc-section__body") {{children.into_view_once()}}
        }
    }
}

/// A smaller heading inside a [`Section`], also listed in the table of contents.
#[component]
pub fn SubSection(
    /// The heading.
    #[prop(into)]
    title: String,
    /// A paragraph under the heading.
    #[prop(into, optional)]
    description: Option<String>,
    /// What the part holds.
    children: Children,
) -> impl IntoView {
    let heading = NodeRef::new();
    TocRegistry::register(title.clone(), heading, true);
    let description = description
        .map(|text| view! { text(class = "doc-section__description") {{text}} }.into_view());

    view! {
        column(class = "doc-subsection") {
            text(node_ref = heading, class = "doc-subsection__title", a11y:role = {Role::Heading}) {{title}}
            {description}
            column(class = "doc-section__body") {{children.into_view_once()}}
        }
    }
}
