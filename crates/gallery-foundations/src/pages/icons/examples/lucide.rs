use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A whole SVG document, as Lucide ships it. `currentColor` follows the element's `color`.
const SPARKLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
  stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l1.9 5.8L19.7 10.7 13.9 12.6 12 18.4 10.1 12.6 4.3 10.7 10.1 8.8Z"/>
</svg>"#;

#[component]
pub fn LucideIcons() -> impl IntoView {
    install_stylesheet("example-icons-lucide", include_str!("lucide.css"));
    let stroke = RwSignal::new_local(2.0);

    view! {
        column(class = "lucide-demo") {
            row(class = "lucide-demo__row") {
                // The gallery's component over a vector element, with the vendored constants.
                {[lucide::CAMERA, lucide::CLOUD_SUN, lucide::MAP_PIN, lucide::MUSIC, lucide::ZAP]
                    .into_iter()
                    .map(|icon| view! { Lucide(icon = icon, size = IconSize::Xl) }.into_view())
                    .collect::<Vec<_>>()}
                // The raw element: a document on `prop:svg`, sized by CSS.
                vector(class = "lucide-demo__raw", prop:svg = SPARKLE, a11y:hidden = true)
            }
            // Lucide is stroked. The stroke width is in the icon's own 24-unit space and comes
            // from a custom property, so a slider can set it for every icon below.
            row(
                class = "lucide-demo__row",
                var:--gallery-icon-stroke = move || Some(format!("{:.2}px", stroke.get()))
            ) {
                {[lucide::BELL, lucide::BOOKMARK, lucide::FOLDER, lucide::SETTINGS, lucide::USER]
                    .into_iter()
                    .map(|icon| view! { Lucide(icon = icon, size = IconSize::Xl) }.into_view())
                    .collect::<Vec<_>>()}
            }
            row(class = "lucide-demo__control") {
                text {"Stroke"}
                Slider(value = stroke, min = 0.5, max = 3.0, step = 0.25, label = "Stroke width")
                text(class = "lucide-demo__value") {{move || format!("{:.2}", stroke.get())}}
            }
        }
    }
}
