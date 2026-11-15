use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::PAGE_COLOURS;
use super::document_colours::DocumentColoursProps;
use super::section::SectionProps;
use super::shape::{Kind, Rgb};
use super::studio::Studio;

/// What the inspector shows with nothing selected: the page's colour, the canvas settings,
/// the document's figures and the colours it uses. It shares the inspector's cell with the
/// design panel and is the same size, so selecting and deselecting cross-fades in place.
#[component]
pub fn PagePanel(studio: Studio) -> impl IntoView {
    let rulers = Binding::controlled(
        Signal::derive_local(move || studio.rulers.get()),
        move |on: bool| studio.rulers.set(on),
    );
    let snapping = Binding::controlled(
        Signal::derive_local(move || studio.snapping.get()),
        move |on: bool| studio.snapping.set(on),
    );
    let colours = PAGE_COLOURS
        .into_iter()
        .map(|c| {
            let rgb = c.map(Rgb);
            let label = rgb.map_or_else(|| "Editor default".to_owned(), |c| c.css());
            view! {
                control(
                    class = "vc-page-colour",
                    tabindex = Focus::Sequential,
                    attr:data-default = rgb.is_none().then(|| "true".to_owned()),
                    attr:data-selected = move || (studio.page.get() == rgb).then(|| "true".to_owned()),
                    style:background-color = rgb.map(|c| c.css()),
                    a11y:role = {Role::RadioButton},
                    a11y:label = label,
                    on:click = move |_| studio.page.set(rgb)
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let count = move |kind: Kind| {
        studio
            .shapes
            .with(|s| s.iter().filter(|s| s.kind == kind).count())
    };
    let extent = move || {
        studio.shapes.track();
        studio
            .content_bounds()
            .map_or_else(|| "–".to_owned(), |b| format!("{:.0} × {:.0}", b.w, b.h))
    };
    let stat = |label: &'static str, value: Box<dyn Fn() -> String>| {
        view! {
            row(class = "vc-stat") {
                text(class = "vc-stat__label") {{label}}
                text(class = "vc-stat__value") {{move || value()}}
            }
        }
        .into_view()
    };

    view! {
        column(class = "vc-panel") {
            Section(title = "Page") {
                row(class = "vc-page-colours", a11y:role = {Role::RadioGroup}, a11y:label = "Page colour") {
                    {colours}
                }
            }
            Section(title = "Canvas") {
                row(class = "vc-setting") {
                    text(class = "vc-setting__label") {"Rulers"}
                    Switch(checked = rulers, size = SwitchSize::Sm, class = "vc-setting__rulers")
                }
                row(class = "vc-setting") {
                    text(class = "vc-setting__label") {"Snap to objects"}
                    Switch(checked = snapping, size = SwitchSize::Sm, class = "vc-setting__snap")
                }
            }
            Section(title = "Document") {
                {stat("Frames", Box::new(move || format!("{}", count(Kind::Frame))))}
                {stat("Layers", Box::new(move || format!("{}", studio.shapes.with(Vec::len))))}
                {stat("Extent", Box::new(extent))}
            }
            Section(title = "Colours in use", class = "vc-section--colours") {
                DocumentColours(studio = studio)
            }
        }
    }
}
