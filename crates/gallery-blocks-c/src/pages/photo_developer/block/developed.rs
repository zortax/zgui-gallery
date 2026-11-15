use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};

use super::grain::GrainProps;
use super::look::{Look, css_rgb};

/// A photo drawn with a look: the image under its `filter` chain, then the overlays that a
/// filter cannot express, each blended onto what is beneath it. The stack isolates its own
/// blending, so the overlays never reach whatever the photo sits on.
#[component]
pub fn Developed(
    #[prop(into)] src: Signal<&'static str, LocalStorage>,
    look: Signal<Look, LocalStorage>,
    /// CSS pixels per preview pixel, so noise reduction blurs a thumbnail as much as the
    /// preview, relative to its size.
    #[prop(into)]
    scale: Signal<f64, LocalStorage>,
    /// Grain is drawn only where it can be seen, in the viewer.
    #[prop(default = false)]
    grain: bool,
    #[prop(into, default = String::new())] label: String,
) -> impl IntoView {
    let filter = move || Some(look.get().filter(scale.get()));
    let lift = move || Some(css_rgb([look.get().lift; 3]));
    let haze = move || Some(format!("{:.3}", look.get().haze));
    let vignette = move || Some(look.get().vignette_image());
    let speckle = grain.then(|| {
        view! { Grain(opacity = Signal::derive_local(move || look.get().grain)) }.into_view()
    });

    view! {
        stack(class = "pd-developed") {
            image(
                src = move || Some(src.get().to_owned()),
                class = "pd-developed__image",
                style:filter = filter,
                a11y:label = label
            )
            box(class = "pd-developed__lift", style:background-color = lift)
            box(class = "pd-developed__haze", style:opacity = haze)
            box(
                class = "pd-developed__cast",
                style:background-color = move || Some(css_rgb(look.get().warmth.rgb)),
                style:opacity = move || Some(format!("{:.3}", look.get().warmth.opacity))
            )
            box(
                class = "pd-developed__cast",
                style:background-color = move || Some(css_rgb(look.get().tint.rgb)),
                style:opacity = move || Some(format!("{:.3}", look.get().tint.opacity))
            ) {}
            {speckle}
            box(class = "pd-developed__vignette", style:background-image = vignette)
        }
    }
}
