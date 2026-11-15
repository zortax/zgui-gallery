use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::grid::Grid;
use super::value::{csv_field, grouped, json_string};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Csv,
    Json,
}

/// Copying out of the grid: the selected cells as tab-separated text, the whole result as CSV
/// or JSON. The rows go in the order the grid shows them.
impl Grid {
    /// The selected cells, one line per row, tabs between columns, NULL as nothing.
    pub fn selection_text(self) -> Option<(String, usize)> {
        let cells = self.cells.get_untracked()?;
        let mut out = String::new();
        let mut count = 0;
        for row in cells.rows() {
            let line: Vec<String> = cells
                .cols()
                .map(|col| {
                    self.value(row, col)
                        .map(|v| v.display())
                        .unwrap_or_default()
                })
                .collect();
            count += line.len();
            out.push_str(&line.join("\t"));
            out.push('\n');
        }
        out.pop();
        Some((out, count))
    }

    /// The whole result, with a header line for CSV and one object per row for JSON.
    pub fn export(self, format: Format) -> Option<(String, usize)> {
        let set = self.data.get_untracked()?;
        let order = self.order.get_untracked();
        let mut out = String::new();
        match format {
            Format::Csv => {
                for (i, column) in set.columns.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    csv_field(&mut out, &column.name);
                }
                for &id in order.iter() {
                    out.push('\n');
                    for (i, value) in set.rows[id as usize].iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        value.write_csv(&mut out);
                    }
                }
            }
            Format::Json => {
                out.push('[');
                for (n, &id) in order.iter().enumerate() {
                    out.push_str(if n == 0 { "\n  {" } else { ",\n  {" });
                    for (i, value) in set.rows[id as usize].iter().enumerate() {
                        if i > 0 {
                            out.push_str(", ");
                        }
                        json_string(&mut out, &set.columns[i].name);
                        out.push_str(": ");
                        value.write_json(&mut out);
                    }
                    out.push('}');
                }
                out.push_str("\n]");
            }
        }
        Some((out, order.len()))
    }
}

/// Puts `text` on the clipboard and says so.
pub fn copy(text: String, title: String, detail: String, toasts: Option<ToastQueue>) {
    if let Some(clipboard) = try_use_clipboard() {
        clipboard.set_text(ClipboardKind::Standard, text);
    }
    if let Some(toasts) = toasts {
        toasts.push(
            Toast::new(title)
                .description(detail)
                .kind(ToastKind::Success),
        );
    }
}

/// `186 KB`, `1.2 MB`.
pub fn size(bytes: usize) -> String {
    if bytes < 1024 * 1024 {
        format!("{} KB", grouped(bytes.div_ceil(1024)))
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
