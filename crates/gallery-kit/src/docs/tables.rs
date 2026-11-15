//! Reference tables: props and keyboard interactions.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// One row of a props table.
#[derive(Copy, Clone, Debug)]
pub struct PropDoc {
    /// The prop name.
    pub name: &'static str,
    /// Its type, as written at the call site.
    pub ty: &'static str,
    /// Its default, or `—` for a required prop.
    pub default: &'static str,
    /// What it does.
    pub description: &'static str,
}

/// One row of a keyboard table.
#[derive(Copy, Clone, Debug)]
pub struct KeyDoc {
    /// The keys, each shown as one key cap. `+`-joined chords go in one entry.
    pub keys: &'static [&'static str],
    /// What they do.
    pub action: &'static str,
}

/// The props of one component part.
#[component]
pub fn PropsTable(
    /// The rows.
    props: &'static [PropDoc],
    /// The component part the table is about, shown as the caption.
    #[prop(into, optional)]
    caption: Option<String>,
) -> impl IntoView {
    let caption =
        caption.map(|caption| view! { text(class = "doc-table__caption") {{caption}} }.into_view());
    view! {
        column(class = "doc-table") {
            {caption}
            Table(columns = "minmax(0, 1.4fr) minmax(0, 1.5fr) minmax(0, 0.7fr) minmax(0, 2fr)", label = "Props") {
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize) {"Prop"}
                        TableHead(index = 1_usize) {"Type"}
                        TableHead(index = 2_usize) {"Default"}
                        TableHead(index = 3_usize) {"Description"}
                    }
                }
                TableBody {
                    {props
                        .iter()
                        .enumerate()
                        .map(|(row, prop)| {
                            view! {
                                TableRow(index = row) {
                                    TableCell(index = 0_usize, header = true) {
                                        text(class = "doc-code doc-code--name") {{prop.name}}
                                    }
                                    TableCell(index = 1_usize) {
                                        text(class = "doc-code doc-code--type") {{prop.ty}}
                                    }
                                    TableCell(index = 2_usize) {
                                        text(class = "doc-code doc-code--default", attr:data-none = matches!(prop.default, "—" | "-" | "–").then(|| "true".to_owned())) {{prop.default}}
                                    }
                                    TableCell(index = 3_usize) {
                                        text(class = "doc-table__text") {{prop.description}}
                                    }
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}

/// The keys a component answers.
#[component]
pub fn KeyboardTable(
    /// The rows.
    keys: &'static [KeyDoc],
) -> impl IntoView {
    view! {
        column(class = "doc-table") {
            Table(columns = "minmax(0, 1fr) minmax(0, 2.4fr)", label = "Keyboard interactions") {
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize) {"Key"}
                        TableHead(index = 1_usize) {"Action"}
                    }
                }
                TableBody {
                    {keys
                        .iter()
                        .enumerate()
                        .map(|(row, entry)| {
                            view! {
                                TableRow(index = row) {
                                    TableCell(index = 0_usize, header = true) {
                                        row(class = "doc-keys") {
                                            {entry
                                                .keys
                                                .iter()
                                                .map(|key| view! { KbdGroup {{chord(key)}} }.into_view())
                                                .collect::<Vec<_>>()}
                                        }
                                    }
                                    TableCell(index = 1_usize) {
                                        text(class = "doc-table__text") {{entry.action}}
                                    }
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}

/// One key cap per `+`-separated part of `keys`.
fn chord(keys: &'static str) -> Vec<impl View> {
    keys.split('+')
        .map(|key| view! { Kbd {{key}} }.into_view())
        .collect()
}
