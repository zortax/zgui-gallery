use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::inspect::PaintField;
use super::shape::Rgb;
use super::studio::Studio;
use super::swatch_grid::SwatchGridProps;

/// A fill or a stroke: a swatch that opens a popover of colours, the hex code as a field, and
/// a button that adds the paint or takes it away. The row is always there; with no paint the
/// swatch is struck through and the field says None.
#[component]
pub fn PaintRow(
    studio: Studio,
    /// What a reader hears it called.
    name: &'static str,
    read: fn(Studio) -> PaintField,
    write: fn(Studio, Option<Rgb>),
    /// The colour the add button gives.
    default: Rgb,
) -> impl IntoView {
    let value = Memo::new(move |_| read(studio));
    let off = Signal::derive_local(move || value.get() == PaintField::Off);
    let swatch = move || match value.get() {
        PaintField::One(Some(c)) => Some(c.css()),
        _ => None,
    };
    let state = move || {
        Some(
            match value.get() {
                PaintField::One(Some(_)) => "paint",
                PaintField::One(None) | PaintField::Off => "none",
                PaintField::Mixed => "mixed",
            }
            .to_owned(),
        )
    };
    let shown = move || match value.get() {
        PaintField::One(Some(c)) => c.hex(),
        PaintField::One(None) => "None".to_owned(),
        PaintField::Mixed => "Mixed".to_owned(),
        PaintField::Off => "–".to_owned(),
    };
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let follow = RenderEffect::new(move |_| {
        let text = shown();
        if !editing.get_untracked() {
            draft.set(text);
        }
    });
    on_cleanup_local(move || drop(follow));
    let field = NodeRef::new();
    let apply = move || {
        if let Some(rgb) = Rgb::parse(&draft.get_untracked())
            && value.get_untracked() != PaintField::One(Some(rgb))
        {
            write(studio, Some(rgb));
            studio.commit();
        }
        draft.set(shown());
    };
    let has_paint = move || matches!(value.get(), PaintField::One(Some(_)) | PaintField::Mixed);
    let toggle = move || {
        write(studio, if has_paint() { None } else { Some(default) });
        studio.commit();
    };

    view! {
        row(class = "vc-paint", attr:data-off = move || off.get().then(|| "true".to_owned())) {
            Popover {
                PopoverTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    class = "vc-paint__swatch",
                    a11y:label = format!("{name} colour")
                ) {
                    box(
                        class = "vc-paint__chip",
                        attr:data-state = state,
                        style:background-color = swatch
                    )
                }
                PopoverContent(
                    placement = Placement::new(Side::Left, Align::Start),
                    offset = 8.0,
                    class = "vc-swatches"
                ) {
                    SwatchGrid(studio = studio, name = name, write = write)
                }
            }
            Input(
                node_ref = field,
                value = draft,
                label = name,
                disabled = off,
                class = "vc-paint__hex",
                on:focus_in = move |_| {
                    editing.set(true);
                    field.select_all();
                },
                on:focus_out = move |_| {
                    apply();
                    editing.set(false);
                },
                on:key_down = move |ev| match &ev.key {
                    Key::Named(NamedKey::Enter) => {
                        apply();
                        field.select_all();
                    }
                    Key::Named(NamedKey::Escape) => {
                        draft.set(shown());
                        field.select_all();
                    }
                    _ => {}
                }
            )
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                disabled = off,
                class = "vc-paint__toggle",
                a11y:label = move || if has_paint() { format!("Remove {name}") } else { format!("Add {name}") },
                on:click = move |_| toggle()
            ) {
                stack(class = "vc-paint__glyphs") {
                    box(class = "vc-paint__glyph", attr:data-shown = move || has_paint().then(|| "true".to_owned())) {
                        Lucide(icon = lucide::MINUS, size = IconSize::Sm)
                    }
                    box(class = "vc-paint__glyph", attr:data-shown = move || (!has_paint()).then(|| "true".to_owned())) {
                        Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                    }
                }
            }
        }
    }
}
