//! Shared building blocks of the zgui gallery.
//!
//! | Module | Contents |
//! |---|---|
//! | [`docs`] | the page frame, sections, examples, prose and reference tables |
//! | [`code`] | read-only highlighted code blocks and the copy button |
//! | [`icons`] | the vendored Lucide set and the component that draws it |
//! | [`theme`] | the theme registry, the selection state and the provider |
//! | [`nav`] | the page registry and the navigation history |

pub mod code;
pub mod docs;
pub mod icons;
pub mod nav;
pub mod prelude;
pub mod theme;
