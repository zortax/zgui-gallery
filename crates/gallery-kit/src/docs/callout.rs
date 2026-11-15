//! A highlighted note inside a page.

use zgui::prelude::*;
use zgui::{component, view};

use crate::icons::{LucideProps, lucide};

/// What a callout is about.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum CalloutKind {
    /// Background that helps.
    #[default]
    Note,
    /// A recommendation.
    Tip,
    /// Something that goes wrong when ignored.
    Warning,
}

impl CalloutKind {
    const fn name(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Tip => "tip",
            Self::Warning => "warning",
        }
    }

    const fn icon(self) -> &'static str {
        match self {
            Self::Note => lucide::INFO,
            Self::Tip => lucide::LIGHTBULB,
            Self::Warning => lucide::TRIANGLE_ALERT,
        }
    }
}

/// A boxed note with an icon and an optional title.
#[component]
pub fn Callout(
    /// What the note is about.
    #[prop(default = CalloutKind::Note)]
    kind: CalloutKind,
    /// A bold first line.
    #[prop(into, optional)]
    title: Option<String>,
    /// The note.
    children: Children,
) -> impl IntoView {
    let title =
        title.map(|title| view! { text(class = "doc-callout__title") {{title}} }.into_view());
    view! {
        row(class = "doc-callout", attr:data-kind = kind.name()) {
            Lucide(icon = kind.icon(), class = "doc-callout__icon")
            column(class = "doc-callout__body") {
                {title}
                {children.into_view_once()}
            }
        }
    }
}
