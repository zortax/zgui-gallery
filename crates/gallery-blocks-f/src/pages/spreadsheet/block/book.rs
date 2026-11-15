use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::FrameHandle;

use super::addr::{Addr, Area};
use super::eval::{Values, evaluate};
use super::format;
use super::model::{Align, SheetData, Style, Widths};
use super::point::Pointing;
use super::value::{Error, Value};

/// Every row is this tall, in CSS pixels. The grid only builds the rows on screen, and it works
/// out which those are from this number, so the style sheet uses it too (as `--sheet-row`).
pub const ROW_H: f32 = 24.0;
/// The column letters' strip.
pub const HEAD_H: f32 = 24.0;
/// The row numbers' strip.
pub const GUTTER_W: f32 = 48.0;

/// How a cell is being edited.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Editing {
    /// Started by typing over the cell: the arrow keys finish the entry and move on.
    Enter,
    /// Started with F2 or a double click: the arrow keys move the caret.
    Edit,
    /// In the formula bar above the grid.
    Bar,
}

/// What a press on the grid is dragging.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Press {
    Cells,
    Columns,
    Rows,
    Fill,
    /// A cell pressed while a formula is being typed, whose address goes into the formula.
    Point,
}

/// Earlier states of every sheet to undo to, and later ones to redo to.
pub type History = (Vec<Vec<SheetData>>, Vec<Vec<SheetData>>);

/// Whether a value is drawn as usual, as a negative number or as an error.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tone {
    Plain,
    Negative,
    Error,
}

/// What one cell shows: its text and how it is drawn.
#[derive(Clone, PartialEq, Debug)]
pub struct Shown {
    pub text: String,
    pub style: Style,
    /// Never `Auto`: numbers have been put right and text left.
    pub align: Align,
    pub tone: Tone,
    /// Left-aligned text with an empty cell to its right runs on over it.
    pub spill: bool,
    /// A number, which shows `####` rather than being cut short when its column is too narrow.
    pub number: bool,
}

/// The workbook and everything the person is doing to it. Every field is a handle, so `Book`
/// is `Copy` and travels into every listener; its methods (here and in `navigate.rs` and
/// `edit.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Book {
    /// What was typed in every cell of every sheet.
    pub sheets: RwSignal<Vec<SheetData>, LocalStorage>,
    pub widths: RwSignal<Vec<Widths>, LocalStorage>,
    /// Every value, worked out again whenever `sheets` changes.
    pub values: RwSignal<Rc<Values>, LocalStorage>,
    /// What each cell of the open sheet shows.
    pub shown: RwSignal<Rc<HashMap<Addr, Shown>>, LocalStorage>,
    /// The sheet whose tab is open.
    pub active: RwSignal<usize, LocalStorage>,
    /// The active cell, and the opposite corner of the selection.
    pub cursor: RwSignal<Addr, LocalStorage>,
    pub anchor: RwSignal<Addr, LocalStorage>,
    pub editing: RwSignal<Option<Editing>, LocalStorage>,
    /// The text being edited, shared by the in-cell editor and the formula bar. While nothing
    /// is edited it holds what was typed in the active cell.
    pub draft: RwSignal<String, LocalStorage>,
    /// The cells a fill-handle drag will write, while it is dragged.
    pub fill_to: RwSignal<Option<Area>, LocalStorage>,
    /// The reference a formula being typed points at, while cells are pressed into it.
    pub pointing: RwSignal<Option<Pointing>, LocalStorage>,
    /// How many steps undo and redo can take.
    pub depth: RwSignal<(usize, usize), LocalStorage>,
    /// The scroll container and the full-size box inside it.
    pub port: NodeRef,
    pub canvas: NodeRef,
    /// The in-cell editor's field and the formula bar's.
    pub editor: NodeRef,
    pub bar: NodeRef,
    pub(super) press: StoredValue<Option<Press>, LocalStorage>,
    /// Where a pressed pointer last was, and the frame that scrolls the grid while it is held
    /// past the grid's edge.
    pub(super) pointer: StoredValue<(f32, f32), LocalStorage>,
    pub(super) edge_scroll: StoredValue<Option<FrameHandle>, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    pub(super) history: StoredValue<History, LocalStorage>,
    /// The cursor, anchor and scroll position each sheet was left at.
    pub(super) views: StoredValue<Vec<(Addr, Addr, f32, f32)>, LocalStorage>,
    pub(super) clip: StoredValue<Option<(usize, Area)>, LocalStorage>,
}

impl Book {
    pub fn new(workbook: Vec<(SheetData, Widths)>, cursor: Addr) -> Self {
        let views = vec![(cursor, cursor, 0.0, 0.0); workbook.len()];
        let (sheets, widths): (Vec<_>, Vec<_>) = workbook.into_iter().unzip();
        let book = Self {
            sheets: RwSignal::new_local(sheets),
            widths: RwSignal::new_local(widths),
            values: RwSignal::new_local(Rc::default()),
            shown: RwSignal::new_local(Rc::default()),
            active: RwSignal::new_local(0),
            cursor: RwSignal::new_local(cursor),
            anchor: RwSignal::new_local(cursor),
            editing: RwSignal::new_local(None),
            draft: RwSignal::new_local(String::new()),
            fill_to: RwSignal::new_local(None),
            pointing: RwSignal::new_local(None),
            depth: RwSignal::new_local((0, 0)),
            port: NodeRef::new(),
            canvas: NodeRef::new(),
            editor: NodeRef::new(),
            bar: NodeRef::new(),
            press: StoredValue::new_local(None),
            pointer: StoredValue::new_local((0.0, 0.0)),
            edge_scroll: StoredValue::new_local(None),
            // Listeners run outside the window's scope, so the clock is taken while it is current.
            timers: StoredValue::new_local(Timers::current()),
            history: StoredValue::new_local((Vec::new(), Vec::new())),
            views: StoredValue::new_local(views),
            clip: StoredValue::new_local(None),
        };

        // Dependent cells recompute: every change to the sheets works the whole workbook out
        // again and hands each cell its new text. Cells whose text did not change do nothing.
        let recalculate = RenderEffect::new(move |_| {
            let values = book.sheets.with(|sheets| evaluate(sheets));
            let sheet = book.active.get();
            let shown = book
                .sheets
                .with(|sheets| shown_cells(&sheets[sheet.min(sheets.len() - 1)], sheet, &values));
            book.values.set(Rc::new(values));
            book.shown.set(Rc::new(shown));
        });
        // While nothing is being edited, the formula bar shows what the active cell holds.
        let follow = RenderEffect::new(move |_| {
            let at = book.cursor.get();
            if book.editing.get().is_none() {
                let input = book
                    .sheets
                    .with(|s| s[book.active.get()].input(at).to_owned());
                book.draft.set(input);
            }
        });
        on_cleanup_local(move || drop((recalculate, follow)));
        book
    }

    /// The selection: the rectangle from the anchor to the active cell.
    pub fn area(self) -> Area {
        Area::spanning(self.anchor.get(), self.cursor.get())
    }

    pub fn area_untracked(self) -> Area {
        Area::spanning(self.anchor.get_untracked(), self.cursor.get_untracked())
    }

    pub fn sheet_names(self) -> Vec<String> {
        self.sheets
            .with(|sheets| sheets.iter().map(|s| s.name.clone()).collect())
    }

    /// The active cell's style, which is what the toolbar shows.
    pub fn active_style(self) -> Style {
        let at = self.cursor.get();
        self.sheets.with(|s| s[self.active.get()].style(at))
    }

    pub fn value(self, at: Addr) -> Value {
        let sheet = self.active.get();
        self.values
            .with(|v| v.get(&(sheet, at)).cloned().unwrap_or_default())
    }

    /// Why the active cell shows an error, when it does.
    pub fn active_error(self) -> Option<Error> {
        match self.value(self.cursor.get()) {
            Value::Error(error) => Some(error),
            _ => None,
        }
    }

    /// Sum, average and count of the numbers in the selection.
    pub fn stats(self) -> (f64, Option<f64>, usize) {
        let area = self.area();
        let sheet = self.active.get();
        self.values.with(|values| {
            let numbers = values
                .iter()
                .filter(|((s, at), _)| *s == sheet && area.contains(*at))
                .filter_map(|(_, v)| v.number());
            let (sum, count) = numbers.fold((0.0, 0), |(sum, n), x| (sum + x, n + 1));
            let average = (count > 0).then(|| sum / count as f64);
            (sum, average, count)
        })
    }

    // ---- geometry, in CSS pixels from the canvas's top-left corner ---------------------------

    pub fn col_width(self, col: u16) -> f32 {
        self.widths.with(|w| w[self.active.get()][usize::from(col)])
    }

    pub fn col_left(self, col: u16) -> f32 {
        self.widths
            .with(|w| GUTTER_W + w[self.active.get()][..usize::from(col)].iter().sum::<f32>())
    }

    /// Left, top, width and height of a rectangle of cells.
    pub fn rect(self, area: Area) -> (f32, f32, f32, f32) {
        let left = self.col_left(area.from.col);
        let right = self.col_left(area.to.col) + self.col_width(area.to.col);
        let top = HEAD_H + area.from.row as f32 * ROW_H;
        (left, top, right - left, area.height() as f32 * ROW_H)
    }

    /// The column track list for every row of the grid: the gutter, then each column.
    pub fn tracks(self) -> String {
        self.widths.with(|w| {
            let mut out = format!("{GUTTER_W}px");
            for width in &w[self.active.get()] {
                out.push_str(&format!(" {width}px"));
            }
            out
        })
    }

    /// The canvas's size: every column, and every row under the letters.
    pub fn extent(self) -> (f32, f32) {
        let width = self.col_left(super::addr::COLS - 1) + self.col_width(super::addr::COLS - 1);
        (width, HEAD_H + super::addr::ROWS as f32 * ROW_H)
    }
}

/// What every stored cell of one sheet shows.
fn shown_cells(sheet: &SheetData, index: usize, values: &Values) -> HashMap<Addr, Shown> {
    let mut out: HashMap<Addr, Shown> = sheet
        .cells
        .iter()
        .map(|(at, cell)| {
            let value = values.get(&(index, *at)).cloned().unwrap_or_default();
            let style = cell.style;
            let tone = match &value {
                Value::Error(_) => Tone::Error,
                Value::Number(n) if *n < 0.0 => Tone::Negative,
                _ => Tone::Plain,
            };
            let align = match (style.align, &value) {
                (Align::Auto, Value::Number(_)) => Align::Right,
                (Align::Auto, Value::Error(_)) => Align::Center,
                (Align::Auto, _) => Align::Left,
                (align, _) => align,
            };
            let text = format::show(&value, style);
            let number = matches!(value, Value::Number(_));
            (
                *at,
                Shown {
                    text,
                    style,
                    align,
                    tone,
                    spill: false,
                    number,
                },
            )
        })
        .collect();
    let blocked: HashSet<Addr> = out
        .iter()
        .filter(|(_, s)| !s.text.is_empty())
        .map(|(at, _)| *at)
        .collect();
    for (at, shown) in &mut out {
        let next = Addr::new(at.col + 1, at.row);
        shown.spill = shown.align == Align::Left
            && matches!(values.get(&(index, *at)), Some(Value::Text(_)))
            && !blocked.contains(&next);
    }
    out
}
