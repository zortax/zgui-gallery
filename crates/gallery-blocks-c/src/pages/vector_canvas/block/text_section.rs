use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::number_format::Format;
use super::scrub_field::ScrubFieldProps;
use super::section::SectionProps;
use super::shape::{Align, Family};
use super::studio::Studio;
use super::type_options::TypeOptionsProps;

/// The type settings of text layers: family, weight, size, line height and alignment. With
/// anything but text selected the section stays, disabled; where text layers differ the
/// choice is empty and says Mixed.
#[component]
pub fn TextSection(studio: Studio) -> impl IntoView {
    let off = Signal::derive_local(move || !studio.all_text());
    let family = Binding::controlled(
        Signal::derive_local(move || {
            studio.text_choice(|s| s.text.as_ref().map(|t| t.family.name().to_owned()))
        }),
        move |name: String| {
            if let Some(family) = Family::from_name(&name) {
                studio.edit_selected(|s| {
                    if let Some(t) = &mut s.text {
                        t.family = family;
                    }
                });
                studio.commit();
            }
        },
    );
    let weight = Binding::controlled(
        Signal::derive_local(move || {
            studio.text_choice(|s| s.text.as_ref().map(|t| t.weight.to_string()))
        }),
        move |value: String| {
            if let Ok(weight) = value.parse::<u16>() {
                studio.edit_selected(|s| {
                    if let Some(t) = &mut s.text {
                        t.weight = weight;
                    }
                });
                studio.commit();
            }
        },
    );
    let align = Binding::controlled(
        Signal::derive_local(move || {
            let key = studio.text_choice(|s| s.text.as_ref().map(|t| t.align.key().to_owned()));
            if key.is_empty() {
                Vec::new()
            } else {
                vec![key]
            }
        }),
        move |value: Vec<String>| {
            if let Some(align) = value.first().and_then(|k| Align::from_key(k)) {
                studio.edit_selected(|s| {
                    if let Some(t) = &mut s.text {
                        t.align = align;
                    }
                });
                studio.commit();
            }
        },
    );

    view! {
        Section(title = "Text", class = "vc-section--text") {
            Select(value = family) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Font family", disabled = off, class = "vc-text__family") {
                    if move || off.get() {
                        SelectValue(placeholder = "–")
                    } else {
                        SelectValue(placeholder = "Mixed")
                    }
                }
                SelectContent {
                    TypeOptions(weights = false)
                }
            }
            box(class = "vc-grid") {
                Select(value = weight) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = "Font weight", disabled = off, class = "vc-text__weight") {
                        if move || off.get() {
                            SelectValue(placeholder = "–")
                        } else {
                            SelectValue(placeholder = "Mixed")
                        }
                    }
                    SelectContent {
                        TypeOptions(weights = true)
                    }
                }
                ScrubField(studio = studio, icon = lucide::A_LARGE_SMALL, name = "Font size",
                    read = |s| s.text_field(|shape| shape.text.as_ref().map(|t| t.size)),
                    write = |s, v| s.edit_selected(|shape| {
                        if let Some(t) = &mut shape.text {
                            t.size = v;
                        }
                    }),
                    format = Format::SIZE, per_px = 0.25, class = "vc-field--size")
                ScrubField(studio = studio, icon = lucide::BASELINE, name = "Line height",
                    read = |s| s.text_field(|shape| shape.text.as_ref().map(|t| t.leading * 100.0)),
                    write = |s, v| s.edit_selected(|shape| {
                        if let Some(t) = &mut shape.text {
                            t.leading = v / 100.0;
                        }
                    }),
                    format = {Format { unit: "%", min: 50.0, max: 300.0, ..Format::PX }},
                    class = "vc-field--leading")
                ToggleGroup(
                    value = align,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    disabled = off,
                    label = "Alignment",
                    class = "vc-text__align"
                ) {
                    ToggleGroupItem(value = "start", label = "Align left") {
                        Lucide(icon = lucide::TEXT_ALIGN_START, size = IconSize::Sm)
                    }
                    ToggleGroupItem(value = "center", label = "Align centre") {
                        Lucide(icon = lucide::TEXT_ALIGN_CENTER, size = IconSize::Sm)
                    }
                    ToggleGroupItem(value = "end", label = "Align right") {
                        Lucide(icon = lucide::TEXT_ALIGN_END, size = IconSize::Sm)
                    }
                }
            }
        }
    }
}
