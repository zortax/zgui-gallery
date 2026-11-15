//! The builder's controls. Each one reads and writes one field of the shared [`Settings`].

use gallery_kit::theme::{THEMES, theme_by_id, use_theme_state};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::settings::{BORDERS, MONO_FAMILIES, SANS_FAMILIES, Settings};

/// The settings, shared by every control.
pub(super) type Shared = RwSignal<Settings, LocalStorage>;

/// A two-way binding onto one field of the settings.
fn field<T: Clone + PartialEq + 'static>(
    settings: Shared,
    get: fn(&Settings) -> T,
    set: fn(&mut Settings, T),
) -> Binding<T> {
    Binding::controlled(
        Signal::derive_local(move || settings.with(get)),
        move |value: T| {
            settings.update(|held| set(held, value));
        },
    )
}

/// A titled group of controls.
#[component]
pub(super) fn ControlGroup(title: &'static str, children: Children) -> impl IntoView {
    view! {
        column(class = "builder-group") {
            text(class = "builder-group__title") {{title}}
            {children.into_view_once()}
        }
    }
}

/// A labelled slider with its value beside the label.
#[component]
pub(super) fn SliderRow(
    label: &'static str,
    #[prop(into)] shown: Signal<String, LocalStorage>,
    value: Binding<f64>,
    min: f64,
    max: f64,
    step: f64,
) -> impl IntoView {
    view! {
        column(class = "builder-row") {
            row(class = "builder-row__label") {
                text(class = "builder-row__name") {{label}}
                text(class = "builder-row__value") {{move || shown.get()}}
            }
            Slider(value = value, min = min, max = max, step = step, label = label)
        }
    }
}

/// The theme the builder starts from, which is the active theme.
#[component]
pub(super) fn BasePicker() -> impl IntoView {
    let state = use_theme_state();
    let value = Binding::controlled(
        Signal::derive_local(move || state.theme.get().id.to_owned()),
        move |id: String| {
            if let Some(theme) = theme_by_id(&id) {
                state.theme.set(theme);
            }
        },
    );
    view! {
        Select(value = value) {
            SelectTrigger(class = "builder-select", label = "Start from") {
                SelectValue(placeholder = "Theme")
            }
            SelectContent {
                ThemeItems()
            }
        }
    }
}

/// One item per theme.
#[component]
fn ThemeItems() -> impl IntoView {
    THEMES
        .iter()
        .map(|theme| view! { SelectItem(value = theme.id) {{theme.name}} }.into_view())
        .collect::<Vec<_>>()
}

/// The primary colour: hue, chroma and a swatch.
#[component]
pub(super) fn PrimaryControls(settings: Shared) -> impl IntoView {
    view! {
        ControlGroup(title = "Primary colour") {
            row(class = "builder-swatches") {
                box(class = "builder-swatch") {}
                box(class = "builder-swatch builder-swatch--ring") {}
                text(class = "builder-row__value") {{move || settings.with(|s| format!("oklch(L {:.3} {:.0})", s.chroma, s.hue))}}
            }
            SliderRow(
                label = "Hue",
                shown = Signal::derive_local(move || settings.with(|s| format!("{:.0}°", s.hue))),
                value = field(settings, |s| s.hue, |s, v| s.hue = v),
                min = 0.0, max = 360.0, step = 1.0
            )
            SliderRow(
                label = "Chroma",
                shown = Signal::derive_local(move || settings.with(|s| format!("{:.3}", s.chroma))),
                value = field(settings, |s| s.chroma, |s, v| s.chroma = v),
                min = 0.0, max = 0.3, step = 0.005
            )
        }
    }
}

/// The neutral tint: whether it is on, its hue and how much of it.
#[component]
pub(super) fn NeutralControls(settings: Shared) -> impl IntoView {
    let off = Signal::derive_local(move || !settings.with(|s| s.tint));
    view! {
        ControlGroup(title = "Neutrals") {
            row(class = "builder-row__label") {
                text(class = "builder-row__name") {"Regenerate from a tint"}
                Switch(checked = field(settings, |s| s.tint, |s, v| s.tint = v))
            }
            column(class = "builder-dim", attr:data-off = move || off.get().then(|| "true".to_owned())) {
                SliderRow(
                    label = "Tint hue",
                    shown = Signal::derive_local(move || settings.with(|s| format!("{:.0}°", s.tint_hue))),
                    value = field(settings, |s| s.tint_hue, |s, v| s.tint_hue = v),
                    min = 0.0, max = 360.0, step = 1.0
                )
                SliderRow(
                    label = "Tint amount",
                    shown = Signal::derive_local(move || settings.with(|s| format!("{:.3}", s.tint_amount))),
                    value = field(settings, |s| s.tint_amount, |s, v| s.tint_amount = v),
                    min = 0.0, max = 0.04, step = 0.002
                )
            }
        }
    }
}

/// Corners, density and borders.
#[component]
pub(super) fn ShapeControls(settings: Shared) -> impl IntoView {
    let border = Binding::controlled(
        Signal::derive_local(move || vec![settings.with(|s| s.border.clone())]),
        move |picked: Vec<String>| {
            if let Some(first) = picked.into_iter().next() {
                settings.update(|s| s.border = first);
            }
        },
    );
    view! {
        ControlGroup(title = "Shape") {
            SliderRow(
                label = "Corner radius",
                shown = Signal::derive_local(move || settings.with(|s| format!("{:.0}px", s.radius))),
                value = field(settings, |s| s.radius, |s, v| s.radius = v),
                min = 0.0, max = 24.0, step = 1.0
            )
            SliderRow(
                label = "Density (space step)",
                shown = Signal::derive_local(move || settings.with(|s| format!("{:.1}px", s.space))),
                value = field(settings, |s| s.space, |s, v| s.space = v),
                min = 2.0, max = 6.0, step = 0.5
            )
            column(class = "builder-row") {
                text(class = "builder-row__name") {"Borders"}
                ToggleGroup(value = border, variant = ToggleVariant::Outline, size = ToggleSize::Sm, label = "Borders", class = "builder-borders") {
                    BorderItems()
                }
            }
        }
    }
}

/// One item per border style.
#[component]
fn BorderItems() -> impl IntoView {
    BORDERS
        .iter()
        .map(|(value, name)| view! { ToggleGroupItem(value = *value) {{*name}} }.into_view())
        .collect::<Vec<_>>()
}

/// Shadow strength and motion speed.
#[component]
pub(super) fn DepthControls(settings: Shared) -> impl IntoView {
    view! {
        ControlGroup(title = "Depth and motion") {
            SliderRow(
                label = "Shadow strength",
                shown = Signal::derive_local(move || settings.with(|s| format!("×{:.1}", s.shadow))),
                value = field(settings, |s| s.shadow, |s, v| s.shadow = v),
                min = 0.0, max = 2.5, step = 0.1
            )
            SliderRow(
                label = "Motion duration",
                shown = Signal::derive_local(move || settings.with(|s| if s.motion <= 0.0 { "instant".to_owned() } else { format!("×{:.2}", s.motion) })),
                value = field(settings, |s| s.motion, |s, v| s.motion = v),
                min = 0.0, max = 3.0, step = 0.25
            )
        }
    }
}

/// The three families.
#[component]
pub(super) fn TypeControls(settings: Shared) -> impl IntoView {
    view! {
        ControlGroup(title = "Type") {
            FontPick(label = "Body", value = field(settings, |s| s.sans.clone(), |s, v| s.sans = v), mono = false)
            FontPick(label = "Headings", value = field(settings, |s| s.heading.clone(), |s, v| s.heading = v), mono = false)
            FontPick(label = "Code", value = field(settings, |s| s.mono.clone(), |s, v| s.mono = v), mono = true)
        }
    }
}

/// One family select.
#[component]
fn FontPick(label: &'static str, value: Binding<String>, mono: bool) -> impl IntoView {
    view! {
        row(class = "builder-font") {
            text(class = "builder-row__name") {{label}}
            Select(value = value) {
                SelectTrigger(class = "builder-select builder-select--font", label = label) {
                    SelectValue()
                }
                SelectContent {
                    FontItems(mono = mono)
                }
            }
        }
    }
}

/// One item per family, each drawn in its own face.
#[component]
fn FontItems(mono: bool) -> impl IntoView {
    let families = if mono { MONO_FAMILIES } else { SANS_FAMILIES };
    families
        .iter()
        .map(|name| {
            let face = format!("\"{name}\", sans-serif");
            view! {
                SelectItem(value = *name, text = name.to_string()) {
                    text(style:font-family = Some(face)) {{*name}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
