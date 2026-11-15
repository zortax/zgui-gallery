use zgui::prelude::*;
use zgui::{component, view};

use super::value::Value;

/// One value as the grid shows it: NULL as a token, so it never reads as an empty string;
/// booleans in their own colour; everything else as text that ellipsizes in its column.
#[component]
pub fn CellValue(value: Value) -> impl IntoView {
    match value {
        Value::Null => view! { text(class = "sqlw-null") {"NULL"} }.into_view(),
        Value::Bool(yes) => view! {
            text(class = "sqlw-v sqlw-v--bool", attr:data-on = {yes.then(|| "true".to_owned())}) {
                {if yes { "true" } else { "false" }}
            }
        }
        .into_view(),
        Value::Text(ref text) if text.is_empty() => {
            view! { text(class = "sqlw-v sqlw-v--empty") {"''"} }.into_view()
        }
        other => {
            let kind = match other {
                Value::Time(_) | Value::Date(_) => "time",
                Value::Uuid(_) => "uuid",
                _ => "text",
            };
            view! { text(class = "sqlw-v", attr:data-kind = kind) {{other.display()}} }.into_view()
        }
    }
}
