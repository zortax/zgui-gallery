//! Frames the gallery puts around a preview so that a control which fills its container has a
//! sensible width. They are presentation of the docs, not part of an example's code.

use zgui::prelude::*;

/// Installs the frame sheet. Every page of this crate calls it.
pub(crate) fn install() {
    install_stylesheet("gallery-b-preview", include_str!("preview.css"));
}
