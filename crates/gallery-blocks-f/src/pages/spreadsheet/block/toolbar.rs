use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::fill_colour::FillColourProps;
use super::model::{Align, NumberKind};
use super::tool_button::{ToolButtonProps, ToolToggleProps};

/// Undo and redo, the number format, bold and italic, alignment and fill. Each control shows
/// the active cell's style and applies to the whole selection.
#[component]
pub fn Toolbar(book: Book) -> impl IntoView {
    let press = |run: fn(Book)| UnsyncCallback::new(move |()| run(book));
    let style = move || book.active_style();

    // The controls speak in strings and booleans and the book keeps enums, so each is
    // controlled: it shows what the active cell says, and a press asks the book to change it.
    let kind = Binding::controlled(
        Signal::derive_local(move || style().kind.key().to_owned()),
        move |key: String| book.set_kind(NumberKind::from_key(&key)),
    );
    let bold = Binding::controlled(
        Signal::derive_local(move || style().bold),
        move |_: bool| book.toggle_bold(),
    );
    let italic = Binding::controlled(
        Signal::derive_local(move || style().italic),
        move |_: bool| book.toggle_italic(),
    );
    let align = Binding::controlled(
        Signal::derive_local(move || match style().align {
            Align::Auto => Vec::new(),
            align => vec![align.key().to_owned()],
        }),
        // Pressing the active alignment again gives the cell back its automatic alignment.
        move |value: Vec<String>| {
            book.set_align(match value.first().map(String::as_str) {
                Some("left") => Align::Left,
                Some("center") => Align::Center,
                Some("right") => Align::Right,
                _ => Align::Auto,
            });
        },
    );

    view! {
        row(class = "sheet-toolbar", a11y:role = {Role::Toolbar}, a11y:label = "Format") {
            ToolButton(
                label = "Undo",
                icon = lucide::UNDO_2,
                disabled = Signal::derive_local(move || book.depth.get().0 == 0),
                on_press = press(Book::undo)
            )
            ToolButton(
                label = "Redo",
                icon = lucide::REDO_2,
                disabled = Signal::derive_local(move || book.depth.get().1 == 0),
                on_press = press(Book::redo)
            )
            Separator(orientation = SeparatorOrientation::Vertical, class = "sheet-toolbar__rule")
            Select(value = kind) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Number format", class = "sheet-toolbar__format") {
                    SelectValue()
                }
                SelectContent { FormatItems() }
            }
            ToolButton(
                label = "Fewer decimals",
                icon = lucide::DECIMALS_ARROW_LEFT,
                on_press = UnsyncCallback::new(move |()| book.bump_decimals(-1))
            )
            ToolButton(
                label = "More decimals",
                icon = lucide::DECIMALS_ARROW_RIGHT,
                on_press = UnsyncCallback::new(move |()| book.bump_decimals(1))
            )
            Separator(orientation = SeparatorOrientation::Vertical, class = "sheet-toolbar__rule")
            ToolToggle(label = "Bold", icon = lucide::BOLD, pressed = bold)
            ToolToggle(label = "Italic", icon = lucide::ITALIC, pressed = italic)
            Separator(orientation = SeparatorOrientation::Vertical, class = "sheet-toolbar__rule")
            ToggleGroup(value = align, size = ToggleSize::Sm, label = "Alignment") {
                ToggleGroupItem(value = "left", label = "Align left") {
                    Lucide(icon = lucide::TEXT_ALIGN_START, size = IconSize::Sm)
                }
                ToggleGroupItem(value = "center", label = "Align centre") {
                    Lucide(icon = lucide::TEXT_ALIGN_CENTER, size = IconSize::Sm)
                }
                ToggleGroupItem(value = "right", label = "Align right") {
                    Lucide(icon = lucide::TEXT_ALIGN_END, size = IconSize::Sm)
                }
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "sheet-toolbar__rule")
            FillColour(book = book)
            spacer()
            ToolButton(
                label = "Clear contents",
                icon = lucide::ERASER,
                on_press = press(Book::clear)
            )
        }
    }
}

/// The number formats. Select content is rebuilt each time it opens, so its items are built
/// by a component of their own rather than captured.
#[component]
fn FormatItems() -> impl IntoView {
    NumberKind::ALL
        .into_iter()
        .map(|kind| view! { SelectItem(value = kind.key()) {{kind.label()}} }.into_view())
        .collect::<Vec<_>>()
}
