//! The building blocks of a documentation page.
//!
//! A page is a [`DocPage`] holding [`Section`]s. A section holds prose, [`Example`]s, code blocks
//! and reference tables. Every section registers in the page's table of contents.

mod callout;
mod example;
mod page;
mod prose;
mod section;
mod tables;
mod toc;

pub use callout::{Callout, CalloutKind, CalloutProps};
pub use example::{Example, ExampleProps};
pub use page::{DocPage, DocPageProps, install_docs_sheet};
pub use prose::{Code, CodeProps, PageLink, PageLinkProps, Prose, ProseProps};
pub use section::{Section, SectionProps, SubSection, SubSectionProps};
pub use tables::{KeyDoc, KeyboardTable, KeyboardTableProps, PropDoc, PropsTable, PropsTableProps};
pub use toc::{Toc, TocEntry, TocProps, provide_toc_slot, use_toc};

/// The props-table row for a prop: `prop!("variant", "ButtonVariant", "Default", "The style.")`.
#[macro_export]
macro_rules! prop {
    ($name:literal, $ty:literal, $default:literal, $description:literal) => {
        $crate::docs::PropDoc {
            name: $name,
            ty: $ty,
            default: $default,
            description: $description,
        }
    };
}
