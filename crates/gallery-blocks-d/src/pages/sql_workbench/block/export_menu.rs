use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::export::{Format, copy, size};
use super::grid::Grid;
use super::value::grouped;
use super::workbench::Workbench;

/// Copies the whole result, or the selected cells, and says what went onto the clipboard.
pub fn export(grid: Grid, format: Option<Format>, toasts: Option<ToastQueue>) {
    let source = grid
        .data
        .with_untracked(|d| d.as_ref().map(|d| d.source.clone()))
        .unwrap_or_default();
    let (copied, title) = match format {
        Some(format) => {
            let Some((text, rows)) = grid.export(format) else {
                return;
            };
            let kind = if format == Format::Csv { "CSV" } else { "JSON" };
            let noun = if rows == 1 { "row" } else { "rows" };
            (text, format!("Copied {} {noun} as {kind}", grouped(rows)))
        }
        None => {
            let Some((text, cells)) = grid.selection_text() else {
                return;
            };
            let noun = if cells == 1 { "cell" } else { "cells" };
            (text, format!("Copied {} {noun}", grouped(cells)))
        }
    };
    let detail = format!("{source} · {}", size(copied.len()));
    copy(copied, title, detail, toasts);
}

/// The Export menu. Copying the selection is disabled while nothing is selected.
#[component]
pub fn ExportMenu(bench: Workbench) -> impl IntoView {
    let grid = bench.grid;
    let toasts = use_toaster();
    let unselected = Signal::derive_local(move || grid.cells.with(Option::is_none));
    let pick =
        move |format: Option<Format>| UnsyncCallback::new(move |()| export(grid, format, toasts));

    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "sqlw-export") {
                Lucide(icon = lucide::DOWNLOAD)
                "Export"
                Lucide(icon = lucide::CHEVRON_DOWN)
            }
            DropdownMenuContent(class = "sqlw-menu") {
                MenuItem(on_select = pick(Some(Format::Csv))) {
                    Lucide(icon = lucide::FILE_SPREADSHEET)
                    "Copy as CSV"
                }
                MenuItem(on_select = pick(Some(Format::Json))) {
                    Lucide(icon = lucide::BRACES)
                    "Copy as JSON"
                }
                MenuSeparator()
                MenuItem(disabled = unselected, shortcut = "Ctrl+C", on_select = pick(None)) {
                    Lucide(icon = lucide::COPY)
                    "Copy selected cells"
                }
            }
        }
    }
}
