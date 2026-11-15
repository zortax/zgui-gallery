//! The component that draws one Lucide icon.

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui_icons::{IconSize, IconStyle, IconVariants};

/// The name the icon sheet is installed under.
const SHEET: &str = "gallery-lucide";

/// Draws one Lucide icon at an [`IconSize`], in the colour of the surrounding text.
///
/// The icon uses the `zui-icon` classes, so zgui-ui components size and space it the same way
/// as their own icons. An icon without a `label` is hidden from assistive technology, which is
/// correct when a visible word beside it carries the meaning.
///
/// ```ignore
/// use gallery_kit::icons::{Lucide, LucideProps, lucide};
///
/// view! {
///     Button { Lucide(icon = lucide::PLUS) "New file" }
/// }
/// ```
#[component]
pub fn Lucide(
    /// Which icon to draw: one of the [`lucide`](crate::icons::lucide) constants.
    #[prop(into)]
    icon: Signal<&'static str, LocalStorage>,
    /// How large to draw it.
    #[prop(default = IconSize::Md)]
    size: IconSize,
    /// What the icon means, when no visible text says it.
    #[prop(into, optional)]
    label: Option<String>,
    /// Classes merged after the icon's own.
    #[prop(into, optional)]
    class: Classes,
    /// Anything else the caller forwarded.
    #[prop(attrs)]
    attrs: Attrs,
) -> impl IntoView {
    install_stylesheet("zui-icon", IconStyle::CSS);
    install_stylesheet(SHEET, include_str!("lucide.css"));
    let variants = IconVariants { size };
    let semantics = Attrs::new().a11y_from(match label {
        Some(text) => A11yBinding::new(Role::Image).label(text),
        None => A11yBinding::new(Role::Image).hidden(true),
    });

    view! {
        vector(
            class = variants.classes(),
            class = IconStyle::CLASS,
            class = "lucide",
            attr:data-size = variants.data_attributes()[0].1,
            prop:svg = move || PropValue::from(icon.get()),
            {..semantics},
            {..attrs},
            class = class
        )
    }
}
