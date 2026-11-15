use zgui::canvas::zgui_color::Color;
use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo;
use zgui::elements::kurbo::Shape as _;
use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::levels::{BINS, Levels, levels};
use super::param::Param;
use super::pointer::fraction;

/// How far the pointer travels to sweep a zone's setting across its whole range.
const SWEEP: f64 = 260.0;

/// The tonal zones along the histogram, left to right, and the setting each one drives.
const ZONES: [(f64, f64, Param); 5] = [
    (0.0, 0.1, Param::Blacks),
    (0.1, 0.35, Param::Shadows),
    (0.35, 0.65, Param::Exposure),
    (0.65, 0.9, Param::Highlights),
    (0.9, 1.0, Param::Whites),
];

fn zone_at(x: f64) -> Param {
    ZONES
        .iter()
        .find(|(from, to, _)| x >= *from && x < *to)
        .map_or(Param::Whites, |z| z.2)
}

/// The histogram, recomputed from the settings on every change and drawn on a canvas: where all
/// three channels overlap it is grey, where two do it is their mix. Hovering names the zone
/// under the pointer, and dragging there changes that zone's setting, as in Lightroom.
#[component]
pub fn Histogram(room: Darkroom) -> impl IntoView {
    let well = NodeRef::new();
    let data = Memo::new(move |_| levels(room.photo(), &room.look.get()));
    let grab = StoredValue::new_local(None::<(f32, f64, Param)>);
    let scrubbing = RwSignal::new_local(false);
    let plot = zgui::elements::canvas()
        .class("pd-histogram__plot")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if w > 0.0 && h > 0.0 {
                data.with(|levels| draw(cx, levels, w, h));
            }
        })
        .into_view();
    let zone_box = move |pick: fn(f64, f64) -> f64| {
        move || {
            let param = room.zone.get()?;
            let (from, to, _) = ZONES.iter().find(|z| z.2 == param)?;
            Some(format!("{:.1}%", pick(*from, *to) * 100.0))
        }
    };
    let photo = move || room.photo();
    let zone_text = move || {
        room.zone
            .get()
            .map_or(String::new(), |p| p.name().to_owned())
    };
    let zone_value = move || {
        room.zone
            .get()
            .map_or(String::new(), |p| p.format(room.value(p)))
    };

    view! {
        column(class = "pd-histogram") {
            stack(
                node_ref = well,
                class = "pd-histogram__well",
                attr:data-scrubbing = move || scrubbing.get().then(|| "true".to_owned()),
                on:pointer_move = move |ev| {
                    if let Some((x0, start, param)) = grab.get_value() {
                        let (min, max) = param.range();
                        let moved = f64::from(ev.position.x.0 - x0) / SWEEP;
                        room.set(param, start + moved * (max - min));
                        return;
                    }
                    if let Some((x, _)) = fraction(well, (ev.position.x.0, ev.position.y.0)) {
                        room.zone.set(Some(zone_at(x)));
                    }
                },
                on:pointer_leave = move |_| {
                    if grab.get_value().is_none() {
                        room.zone.set(None);
                    }
                },
                on:pointer_down = move |ev| {
                    let Some((x, _)) = fraction(well, (ev.position.x.0, ev.position.y.0)) else {
                        return;
                    };
                    if !ev.primary {
                        return;
                    }
                    let param = zone_at(x);
                    ev.capture_pointer();
                    room.zone.set(Some(param));
                    grab.set_value(Some((ev.position.x.0, room.value(param), param)));
                    scrubbing.set(true);
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        grab.set_value(None);
                        scrubbing.set(false);
                        room.commit();
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                }
            ) {
                {plot}
                box(class = "pd-histogram__grid")
                box(
                    class = "pd-histogram__zone",
                    attr:data-shown = move || room.zone.get().map(|_| "true".to_owned()),
                    style:left = zone_box(|from, _| from),
                    style:width = zone_box(|from, to| to - from)
                )
                box(
                    class = "pd-histogram__clip",
                    attr:data-side = "low",
                    attr:data-on = move || data.with(|l| l.clips_shadows).then(|| "true".to_owned())
                )
                box(
                    class = "pd-histogram__clip",
                    attr:data-side = "high",
                    attr:data-on = move || data.with(|l| l.clips_highlights).then(|| "true".to_owned())
                )
            }
            // The exposure details and the zone readout share one line; hovering swaps them.
            stack(
                class = "pd-histogram__meta",
                attr:data-zone = move || room.zone.get().map(|_| "true".to_owned())
            ) {
                row(class = "pd-histogram__exif") {
                    text(class = "pd-histogram__fact") {{move || format!("ISO {}", photo().iso)}}
                    text(class = "pd-histogram__fact") {{move || format!("{:.0} mm", photo().focal)}}
                    text(class = "pd-histogram__fact") {{move || format!("ƒ/{:.1}", photo().aperture)}}
                    text(class = "pd-histogram__fact") {{move || format!("{} s", photo().shutter)}}
                }
                row(class = "pd-histogram__readout") {
                    text(class = "pd-histogram__zone-name") {{move || zone_text()}}
                    text(class = "pd-histogram__zone-value") {{move || zone_value()}}
                }
            }
        }
    }
}

/// One bar per bin, split where the channels overlap: grey up to the lowest channel, the mix
/// of the other two up to the middle one, and the tallest channel's own colour above that.
fn draw(cx: &mut DrawCx<'_>, levels: &Levels, w: f64, h: f64) {
    const RGB: [[f32; 3]; 3] = [[0.92, 0.3, 0.3], [0.35, 0.82, 0.38], [0.36, 0.52, 1.0]];
    let mix = |a: usize, b: usize| {
        let (x, y) = (RGB[a], RGB[b]);
        [0, 1, 2].map(|i| (x[i] + y[i]) * 0.55)
    };
    let mut paths: Vec<([f32; 3], kurbo::BezPath)> = Vec::new();
    let mut add = |color: [f32; 3], rect: kurbo::Rect| {
        if rect.height() <= 0.01 {
            return;
        }
        let index = match paths.iter().position(|(c, _)| *c == color) {
            Some(i) => i,
            None => {
                paths.push((color, kurbo::BezPath::new()));
                paths.len() - 1
            }
        };
        paths[index].1.extend(rect.path_elements(0.1));
    };
    let bar = w / BINS as f64;
    let [red, green, blue] = &levels.channels;
    let bins = red
        .iter()
        .zip(green)
        .zip(blue)
        .map(|((r, g), b)| [*r, *g, *b]);
    for (i, bin) in bins.enumerate() {
        let mut order = [0usize, 1, 2];
        let height = |c: usize| f64::from(bin[c]) * h;
        order.sort_by(|a, b| height(*a).total_cmp(&height(*b)));
        let [low, mid, high] = order;
        let (x0, x1) = (i as f64 * bar, (i + 1) as f64 * bar + 0.4);
        let y = |v: f64| h - v;
        add(
            [0.7, 0.7, 0.72],
            kurbo::Rect::new(x0, y(height(low)), x1, h),
        );
        add(
            mix(mid, high),
            kurbo::Rect::new(x0, y(height(mid)), x1, y(height(low))),
        );
        add(
            RGB[high],
            kurbo::Rect::new(x0, y(height(high)), x1, y(height(mid))),
        );
    }
    for (color, path) in paths {
        cx.scene.push(
            ShapeBuilder::new(path)
                .fill(Brush::Solid(Color::srgb(
                    color[0], color[1], color[2], 0.82,
                )))
                .build(),
        );
    }
}
