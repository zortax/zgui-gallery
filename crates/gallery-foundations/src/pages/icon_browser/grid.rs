//! The virtualised grid: rows of icons, of which only the visible rows exist.

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::Selector;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::state::Browser;

/// The height of one row of cells, gap included, in CSS pixels.
const ROW: f32 = 92.0;
/// The narrowest a cell may be, in CSS pixels.
const MIN_CELL: f32 = 104.0;

/// The grid's geometry: the scroll container, its columns and its scroll position.
#[derive(Copy, Clone)]
pub(crate) struct GridLayout {
    port: NodeRef,
    columns: Memo<usize>,
    scroll: Signal<ScrollPosition, LocalStorage>,
}

impl GridLayout {
    /// Watches the grid's scroll container, once it exists.
    pub(crate) fn new() -> Self {
        let port = NodeRef::new();
        let width = port.observe_content_size();
        // As many columns as fit; the cells share the width between them.
        let columns = Memo::new(move |_| {
            let css = width.get().width.0 / port.scale().max(0.5);
            ((css / MIN_CELL).floor() as usize).max(1)
        });
        Self {
            port,
            columns,
            scroll: port.observe_scroll(),
        }
    }

    /// Moves the selection with the arrow keys and keeps it in view. Left and Right stay with a
    /// focused text field, which needs them for its caret.
    pub(crate) fn keys(self, browser: Browser) -> impl Fn(&mut EventCx<'_, events::KeyDown>) {
        move |ev| {
            let cols = self.columns.get_untracked() as isize;
            let step = match ev.key {
                Key::Named(NamedKey::ArrowLeft) if !focus_is_text_entry() => -1,
                Key::Named(NamedKey::ArrowRight) if !focus_is_text_entry() => 1,
                Key::Named(NamedKey::ArrowUp) => -cols,
                Key::Named(NamedKey::ArrowDown) => cols,
                _ => return,
            };
            ev.prevent_default();
            let next = browser.matches.with_untracked(|matches| {
                let at = browser
                    .selected
                    .get_untracked()
                    .and_then(|selected| matches.iter().position(|index| *index == selected));
                let last = matches.len() as isize - 1;
                let position = at.map_or(0, |at| (at as isize + step).clamp(0, last));
                matches
                    .get(position as usize)
                    .map(|index| (*index, position as usize))
            });
            if let Some((index, position)) = next {
                browser.selected.set(Some(index));
                let row = position / self.columns.get_untracked();
                reveal(self.port, self.scroll.get_untracked(), row);
            }
        }
    }
}

/// The grid of matches.
#[component]
pub(crate) fn IconGrid(browser: Browser, layout: GridLayout) -> impl IntoView {
    let GridLayout { port, columns, .. } = layout;
    let rows = Signal::derive_local(move || {
        let count = browser.matches.with(Vec::len);
        count.div_ceil(columns.get())
    });
    // One subscription per watched cell: moving the selection wakes two cells, not all of them.
    let selector = StoredValue::new_local(Selector::new(move || browser.selected.get()));

    view! {
        box(
            class = "ib-grid",
            var:--ib-columns = move || Some(columns.get().to_string()),
            var:--zui-icon-md = move || Some(format!("{}px", browser.size_px()))
        ) {
            if move || browser.matches.with(Vec::is_empty) {
                column(class = "ib-grid__empty") {
                    Lucide(icon = lucide::SEARCH_X, size = IconSize::Xl)
                    text(class = "ib-grid__empty-title") {"No icons match"}
                    text {
                        {move || format!("Nothing for \u{201c}{}\u{201d}.", browser.query.get())}
                    }
                }
            } else {
                VirtualList(
                    count = rows,
                    row_size = ROW,
                    overscan = 2_usize,
                    label = "Icons",
                    node_ref = port,
                    class = "ib-grid__list",
                    row = move |row: usize| view! {
                        IconRow(browser, row, columns, selector)
                    }
                )
            }
        }
    }
}

/// Scrolls the list so that `row` is inside the scrollport.
fn reveal(port: NodeRef, at: ScrollPosition, row: usize) {
    let scale = port.scale();
    let top = row as f32 * ROW * scale;
    let bottom = top + ROW * scale;
    let (offset, height) = (at.offset.y.0, at.scrollport.height.0);
    let target = if top < offset {
        top
    } else if bottom > offset + height {
        bottom - height
    } else {
        return;
    };
    port.scroll_to(
        ScrollTarget::Offset(Point::new(DevicePx(0.0), DevicePx(target))),
        ScrollBehavior::Instant,
    );
}

/// One row of the grid. Rows are keyed by position, so a row reads the matches it shows and
/// follows a new search without being rebuilt.
#[component]
fn IconRow(
    browser: Browser,
    row: usize,
    columns: Memo<usize>,
    selector: StoredValue<Selector<Option<u16>>, LocalStorage>,
) -> impl IntoView {
    let cells = move || {
        let columns = columns.get();
        browser.matches.with(|matches| {
            matches
                .iter()
                .skip(row * columns)
                .take(columns)
                .copied()
                .collect::<Vec<u16>>()
        })
    };

    view! {
        box(class = "ib-row") {
            for index in move || cells(), key = |index: &u16| *index {
                IconCell(browser = browser, index = index, selector = selector)
            }
        }
    }
}

/// One icon: its drawing and its name.
#[component]
fn IconCell(
    browser: Browser,
    index: u16,
    selector: StoredValue<Selector<Option<u16>>, LocalStorage>,
) -> impl IntoView {
    let entry = &lucide::ALL[usize::from(index)];
    let selected = move || selector.with_value(|selector| selector.is_selected(&Some(index)));

    view! {
        control(
            class = "ib-cell",
            attr:data-selected = move || selected().then(|| "true".to_owned()),
            attr:data-deprecated = entry.deprecated.then(|| "true".to_owned()),
            a11y:role = Role::Button,
            a11y:label = entry.name,
            a11y:selected = selected,
            on:click = move |_| browser.selected.set(Some(index))
        ) {
            Lucide(icon = entry.svg)
            text(class = "ib-cell__name") {{entry.name}}
        }
    }
}
