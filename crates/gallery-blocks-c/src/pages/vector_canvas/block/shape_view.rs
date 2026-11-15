use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::elements::kurbo::{Affine, BezPath};
use zgui::prelude::*;
use zgui::{component, view};

use super::frame_contents::FrameContentsProps;
use super::placed::px;
use super::shape::{Kind, PathData, Shape};
use super::studio::{Press, Studio};
use super::text_edit::TextEditProps;
use super::tree;

/// A path written in its own box, stretched onto `w` by `h`.
fn fitted(path: &PathData, w: f64, h: f64) -> String {
    let Ok(outline) = BezPath::from_svg(&path.d) else {
        return String::new();
    };
    let stretch = Affine::scale_non_uniform(w / path.size.0.max(1e-6), h / path.size.1.max(1e-6));
    (stretch * outline).to_svg()
}

/// One layer of the document, placed in world units. Its paint comes straight from the
/// shape: fill as a background, stroke as a border, rotation as a transform about its centre.
///
/// A frame holds what sits in it and clips it to its box. A press only records the innermost
/// layer it landed on and goes on to the canvas, which decides what the press means for the
/// tool in use.
#[component]
pub fn ShapeView(studio: Studio, id: u32) -> impl IntoView {
    // Only a change to this shape reaches its styles, not a change to any other.
    let shape = Memo::new(move |_| studio.shape(id));
    let kind = studio
        .shape_untracked(id)
        .map_or(Kind::Rectangle, |s| s.kind);
    let read =
        move |f: fn(&Shape) -> Option<String>| move || shape.with(|s| s.as_ref().and_then(f));
    let hidden = move || studio.shapes.with(|s| tree::hidden(s, id));
    let editing = move || studio.editing.get() == Some(id);

    let body = match kind {
        Kind::Text => AnyView::new(view! {
            text(class = "vc-shape__text") {{move || shape.with(|s| {
                s.as_ref().and_then(|s| s.text.as_ref()).map(|t| t.content.clone()).unwrap_or_default()
            })}}
            if move || editing() {
                TextEdit(studio = studio, id = id)
            } else {}
        }),
        Kind::Path => AnyView::new(view! {
            vector(
                class = "vc-shape__path",
                prop:d = move || PropValue::from(shape.with(|s| {
                    s.as_ref()
                        .and_then(|s| s.path.as_ref().map(|p| fitted(p, s.rect.w, s.rect.h)))
                        .unwrap_or_default()
                }).as_str()),
                var:--zgui-fill = read(|s| Some(s.fill.map_or("none".to_owned(), |c| c.css()))),
                var:--zgui-stroke = read(|s| Some(s.stroke.map_or("none".to_owned(), |c| c.css()))),
                var:--zgui-stroke-width = read(|s| px(s.stroke_width))
            )
        }),
        Kind::Image => AnyView::new(view! {
            box(
                class = "vc-shape__glyph",
                style:width = read(|s| px(s.rect.w.min(s.rect.h) * 0.22)),
                style:height = read(|s| px(s.rect.w.min(s.rect.h) * 0.22))
            ) {
                Lucide(icon = lucide::IMAGE, size = IconSize::Lg)
            }
        }),
        Kind::Frame => AnyView::new(view! { FrameContents(studio = studio, id = id) }),
        _ => AnyView::new(()),
    };
    let target = move || studio.shapes.with_untracked(|s| tree::click_target(s, id));

    view! {
        box(
            class = "vc-shape",
            attr:data-kind = kind.key(),
            attr:data-editing = move || editing().then(|| "true".to_owned()),
            style:left = read(|s| px(s.rect.x)),
            style:top = read(|s| px(s.rect.y)),
            style:width = read(|s| px(s.rect.w)),
            style:height = read(|s| px(s.rect.h)),
            style:transform = read(|s| (s.rotation != 0.0).then(|| format!("rotate({:.3}deg)", s.rotation))),
            style:opacity = read(|s| (s.opacity < 1.0).then(|| format!("{:.3}", s.opacity))),
            style:visibility = move || hidden().then(|| "hidden".to_owned()),
            style:background-color = read(|s| s.fill.filter(|_| s.kind.has_paint() && s.kind != Kind::Text && s.kind != Kind::Path).map(|c| c.css())),
            style:border = read(|s| s.stroke.filter(|_| matches!(s.kind, Kind::Frame | Kind::Rectangle | Kind::Ellipse | Kind::Image)).map(|c| format!("{:.2}px solid {}", s.stroke_width, c.css()))),
            style:border-radius = read(|s| (s.kind != Kind::Ellipse && s.radius > 0.0).then(|| format!("{:.2}px", s.radius))),
            style:color = read(|s| s.fill.filter(|_| s.kind == Kind::Text).map(|c| c.css())),
            style:font-family = read(|s| s.text.as_ref().map(|t| format!("\"{}\"", t.family.name()))),
            style:font-size = read(|s| s.text.as_ref().and_then(|t| px(t.size))),
            style:font-weight = read(|s| s.text.as_ref().map(|t| t.weight.to_string())),
            style:line-height = read(|s| s.text.as_ref().map(|t| format!("{:.3}", t.leading))),
            style:text-align = read(|s| s.text.as_ref().map(|t| t.align.css().to_owned())),
            a11y:hidden = true,
            on:pointer_down = move |_| {
                if studio.pressed.get_value().is_none() {
                    studio.pressed.set_value(Some(Press { id, label: false }));
                }
            },
            // Leaving a layer inside a frame is still being over the frame.
            on:pointer_enter = move |_| studio.hover.set(Some(target())),
            on:pointer_leave = move |_| {
                if studio.hover.get_untracked() == Some(target()) {
                    let frame = studio.shapes.with_untracked(|s| tree::clipping_frame(s, id));
                    studio.hover.set(frame);
                }
            },
            // Double-clicking a text layer types into it, and double-clicking inside a group
            // selects the shape itself.
            on:double_click = move |_| {
                let Some(s) = studio.shape_untracked(id) else { return };
                if s.kind == Kind::Text && !s.locked {
                    studio.select_only(vec![id]);
                    studio.editing.set(Some(id));
                } else if s.parent.is_some() {
                    studio.select_only(vec![id]);
                }
            }
        ) {
            {body}
        }
    }
}
