use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::editing::Axis;
use super::layer_toggles::LayerTogglesProps;
use super::number_format::Format;
use super::paint_row::PaintRowProps;
use super::scrub_field::ScrubFieldProps;
use super::section::SectionProps;
use super::shape::Rgb;
use super::studio::Studio;
use super::text_section::TextSectionProps;

/// The properties of the selection: its box, its layer settings, its fill and stroke, and its
/// type. Every section is always there, so the panel never changes height; what does not apply
/// to the selection is disabled.
#[component]
pub fn DesignPanel(studio: Studio) -> impl IntoView {
    view! {
        column(class = "vc-panel") {
            Section(title = "Layout") {
                box(class = "vc-grid") {
                    ScrubField(studio = studio, letter = "X", name = "X position",
                        read = |s| s.axis(Axis::X), write = |s, v| s.set_axis(Axis::X, v),
                        format = Format::PX, class = "vc-field--x")
                    ScrubField(studio = studio, letter = "Y", name = "Y position",
                        read = |s| s.axis(Axis::Y), write = |s, v| s.set_axis(Axis::Y, v),
                        format = Format::PX, class = "vc-field--y")
                    ScrubField(studio = studio, letter = "W", name = "Width",
                        read = |s| s.axis(Axis::W), write = |s, v| s.set_axis(Axis::W, v),
                        format = Format::SIZE, class = "vc-field--w")
                    ScrubField(studio = studio, letter = "H", name = "Height",
                        read = |s| s.axis(Axis::H), write = |s, v| s.set_axis(Axis::H, v),
                        format = Format::SIZE, class = "vc-field--h")
                    ScrubField(studio = studio, icon = lucide::ROTATE_CW, name = "Rotation",
                        read = Studio::rotation, write = Studio::set_rotation,
                        format = Format::DEGREES, class = "vc-field--rotation")
                    ScrubField(studio = studio, icon = lucide::SQUARE_ROUND_CORNER, name = "Corner radius",
                        read = Studio::radius,
                        write = |s, v| s.edit_selected(|shape| {
                            if shape.kind.has_radius() {
                                shape.radius = v;
                            }
                        }),
                        format = Format::POSITIVE, per_px = 0.5, class = "vc-field--radius")
                }
            }
            Section(title = "Layer") {
                box(class = "vc-grid") {
                    ScrubField(studio = studio, icon = lucide::BLEND, name = "Opacity",
                        read = Studio::opacity,
                        write = |s, v| s.edit_selected(|shape| shape.opacity = v / 100.0),
                        format = Format::PERCENT, per_px = 0.5, class = "vc-field--opacity")
                    LayerToggles(studio = studio)
                }
            }
            Section(title = "Fill") {
                PaintRow(studio = studio, name = "Fill", read = Studio::fill,
                    write = |s, rgb| s.edit_selected(|shape| {
                        if shape.kind.has_paint() {
                            shape.fill = rgb;
                        }
                    }),
                    default = Rgb(0xD9D9D9))
            }
            Section(title = "Stroke") {
                PaintRow(studio = studio, name = "Stroke", read = Studio::stroke,
                    write = |s, rgb| s.edit_selected(|shape| {
                        if shape.kind.has_paint() {
                            shape.stroke = rgb;
                        }
                    }),
                    default = Rgb(0x14161A))
                box(class = "vc-grid") {
                    ScrubField(studio = studio, icon = lucide::PEN_LINE, name = "Stroke weight",
                        read = Studio::stroke_width,
                        write = |s, v| s.edit_selected(|shape| {
                            if shape.stroke.is_some() {
                                shape.stroke_width = v;
                            }
                        }),
                        format = {Format { decimals: 1, ..Format::POSITIVE }}, per_px = 0.1,
                        class = "vc-field--weight")
                }
            }
            TextSection(studio = studio)
        }
    }
}
