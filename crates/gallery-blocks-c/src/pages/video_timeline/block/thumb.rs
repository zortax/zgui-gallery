use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::MEDIA;
use super::media::Look;

/// A source's poster frame in CSS: gradients and a few shapes in its colours, the same picture
/// the viewer plays, at a fixed 16:9 size.
#[component]
pub fn Thumb(media: usize, #[prop(into, optional)] class: Classes) -> impl IntoView {
    let m = &MEDIA[media];
    let look = match m.look {
        Look::Horizon => "horizon",
        Look::Bars => "bars",
        Look::Rings => "rings",
        Look::Title | Look::Strap => "title",
        Look::Wave => "wave",
    };
    let background = match m.look {
        Look::Horizon => format!(
            "linear-gradient(180deg, {} 0%, {} 62%, {} 62%, {} 100%)",
            m.css(0),
            m.css(1),
            m.css(2),
            m.css(2)
        ),
        Look::Bars => "linear-gradient(90deg, #bfbfbf 0%, #bfbfbf 14.3%, #bfbf00 14.3%, \
                       #bfbf00 28.6%, #00bfbf 28.6%, #00bfbf 42.9%, #00bf00 42.9%, #00bf00 57.1%, \
                       #bf00bf 57.1%, #bf00bf 71.4%, #bf0000 71.4%, #bf0000 85.7%, #0000bf 85.7%, \
                       #0000bf 100%)"
            .to_owned(),
        Look::Rings => format!(
            "radial-gradient(circle, {} 0%, {} 18%, {} 30%, {} 44%, {} 58%, {} 100%)",
            m.css(1),
            m.css(0),
            m.css(1),
            m.css(0),
            m.css(1),
            m.css(2)
        ),
        Look::Title | Look::Strap | Look::Wave => {
            format!(
                "linear-gradient(135deg, {} 0%, {} 100%)",
                m.css(1),
                m.css(2)
            )
        }
    };
    let mark = match m.look {
        Look::Horizon => AnyView::new(view! { box(class = "vt-thumb__sun") }),
        Look::Bars => AnyView::new(view! { box(class = "vt-thumb__base") }),
        Look::Rings => AnyView::new(view! { box(class = "vt-thumb__square") }),
        Look::Wave => {
            AnyView::new(view! { Lucide(icon = lucide::AUDIO_LINES, size = IconSize::Sm) })
        }
        Look::Title | Look::Strap => {
            AnyView::new(view! { Lucide(icon = lucide::TYPE, size = IconSize::Sm) })
        }
    };
    view! {
        box(
            class = "vt-thumb",
            class = class,
            attr:data-look = look,
            style:background-image = background,
            a11y:hidden = true
        ) {
            {mark}
        }
    }
}
