use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data;
use super::editor::Editor;
use super::swatch_grid::SwatchGridProps;

/// A colour from a fixed palette: a button with the chip and the colour's name, which opens a
/// popover of the palette's sixteen swatches.
#[component]
pub fn SwatchField(
    editor: Editor,
    /// What a reader hears it called.
    name: &'static str,
    palette: &'static [(&'static str, u32); 16],
    read: fn(Editor) -> Option<usize>,
    write: fn(Editor, usize),
    /// The undo step's name, `{}` standing for the selected object's.
    undo: &'static str,
) -> impl IntoView {
    let value = Memo::new(move |_| read(editor));
    let chip = move || value.get().map(|i| data::hex(palette[i].1));
    let label = move || {
        value
            .get()
            .map_or_else(|| "–".to_owned(), |i| palette[i].0.to_owned())
    };

    view! {
        Popover {
            PopoverTrigger(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "sv-swatch-field",
                a11y:label = move || format!("{name}: {}", label())
            ) {
                box(class = "sv-swatch-field__chip", style:background-color = chip)
                text(class = "sv-swatch-field__name") {{move || label()}}
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            PopoverContent(
                placement = Placement::new(Side::Left, Align::Start),
                offset = 8.0,
                class = "sv-swatches"
            ) {
                SwatchGrid(
                    editor = editor,
                    name = name,
                    palette = palette,
                    read = read,
                    write = write,
                    undo = undo
                )
            }
        }
    }
}
