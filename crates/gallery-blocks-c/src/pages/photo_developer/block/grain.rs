use zgui::canvas::zgui_color::Color;
use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo;
use zgui::elements::kurbo::Shape as _;
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};

/// How big one speck of grain is, in CSS pixels.
const SPECK: f64 = 1.2;

/// Film grain: light and dark specks scattered from a fixed seed. The specks are drawn once per
/// size; the amount is the element's opacity, so moving the slider redraws nothing.
#[component]
pub fn Grain(opacity: Signal<f64, LocalStorage>) -> impl IntoView {
    let specks = zgui::elements::canvas()
        .class("pd-grain__specks")
        .draw(|cx| {
            let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if width <= 0.0 || height <= 0.0 {
                return;
            }
            let mut seed = 0x9e37_79b9_u32;
            let mut next = move || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                f64::from(seed) / f64::from(u32::MAX)
            };
            let (mut light, mut dark) = (kurbo::BezPath::new(), kurbo::BezPath::new());
            let count = (width * height / (SPECK * SPECK * 5.0)) as usize;
            for i in 0..count {
                let (x, y) = (next() * width, next() * height);
                let size = SPECK * (0.5 + next() * 0.7);
                let speck = kurbo::Rect::new(x, y, x + size, y + size).path_elements(0.1);
                if i % 2 == 0 {
                    light.extend(speck);
                } else {
                    dark.extend(speck);
                }
            }
            for (path, grey) in [(light, 0.92), (dark, 0.05)] {
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .fill(Brush::Solid(Color::srgb(grey, grey, grey, 0.45)))
                        .build(),
                );
            }
        })
        .into_view();
    view! {
        box(class = "pd-grain", style:opacity = move || Some(format!("{:.3}", opacity.get()))) {
            {specks}
        }
    }
}
