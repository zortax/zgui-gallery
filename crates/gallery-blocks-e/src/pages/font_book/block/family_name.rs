use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::data::FAMILIES;

/// A family's name set in the family itself, with the characters the search matched
/// coloured. Only the colour changes, so a match never changes the name's width.
#[component]
pub fn FamilyName(book: Book, index: usize) -> impl IntoView {
    let spec = &FAMILIES[index];
    let pieces = move || {
        book.hits
            .with(|hits| runs(spec.name, &hits[index]))
            .into_iter()
            .enumerate()
            .collect::<Vec<_>>()
    };

    view! {
        text(class = "fb-name", style:font-family = spec.stack) {
            for run in move || pieces(), key = |run: &(usize, (String, bool))| run.clone() {
                text(class = "fb-name__run", attr:data-hit = {run.1.1.then(|| "true".to_owned())}) {{run.1.0.clone()}}
            }
        }
    }
}

/// Splits `name` into runs that are and are not among `hits`.
fn runs(name: &str, hits: &[usize]) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for (i, c) in name.chars().enumerate() {
        let hit = hits.contains(&i);
        match out.last_mut() {
            Some((run, was)) if *was == hit => run.push(c),
            _ => out.push((c.to_string(), hit)),
        }
    }
    out
}
