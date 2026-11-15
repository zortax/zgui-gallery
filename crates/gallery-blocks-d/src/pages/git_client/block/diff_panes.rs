use std::rc::Rc;
use std::sync::Arc;

use zgui::prelude::*;
use zgui::{component, view};

use super::diff::FileDiff;
use super::diff_docs::{Pane, build};
use super::diff_view::DiffSource;
use super::hunk_block::HunkBlockProps;
use super::hunk_editor::{HunkEditorProps, PaneView};
use super::repo::Repo;

/// One file's hunks, twice: as one column, and as the two sides next to each other.
///
/// Both layouts are mounted in one stacked cell and the switch only changes which is visible,
/// so switching is instant, keeps each layout's scroll position, and never moves the header.
/// Each layout scrolls in a region that keeps its scrollbar gutter at all times.
#[component]
pub fn DiffPanes(repo: Repo, file: Arc<FileDiff>, source: DiffSource) -> impl IntoView {
    let docs = build(&file);
    let language = file.language();
    let view_of = |pane: &Pane, cells: u16| PaneView {
        document: pane.document(),
        decorations: Rc::new(pane.decorations()),
        marks: Rc::new(pane.marks()),
        gutter: pane.gutter(),
        cells,
    };
    let (unified, left, right) = (
        view_of(&docs.unified, 2 * docs.cells),
        view_of(&docs.left, docs.cells),
        view_of(&docs.right, docs.cells),
    );
    let block = |index: usize, body: AnyView| {
        view! { HunkBlock(repo = repo, file = Arc::clone(&file), index = index, source = source) { {body} } }.into_view()
    };
    let one_column = docs
        .hunks
        .iter()
        .enumerate()
        .map(|(index, (lines, _))| {
            let editor = view! { HunkEditor(pane = unified.clone(), window = lines.clone(), language = language) };
            block(index, AnyView::new(editor))
        })
        .collect::<Vec<_>>();
    let two_columns = docs
        .hunks
        .iter()
        .enumerate()
        .map(|(index, (_, rows))| {
            let sides = view! {
                row(class = "gitc-hunk__sides") {
                    HunkEditor(pane = left.clone(), window = rows.clone(), language = language)
                    HunkEditor(pane = right.clone(), window = rows.clone(), language = language)
                }
            };
            block(index, AnyView::new(sides))
        })
        .collect::<Vec<_>>();
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        stack(class = "gitc-diff__modes") {
            box(
                class = "gitc-diff__pane",
                attr:data-on = move || on(!repo.split.get())
            ) {
                column(class = "gitc-diff__hunks") { {one_column} }
            }
            box(
                class = "gitc-diff__pane",
                attr:data-on = move || on(repo.split.get())
            ) {
                column(class = "gitc-diff__hunks") { {two_columns} }
            }
        }
    }
}
