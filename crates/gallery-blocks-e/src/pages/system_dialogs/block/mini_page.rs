use zgui::prelude::*;
use zgui::{component, view};

use super::dialogs::Dialogs;
use super::sheet_layout::Sheet;

/// One page of the document on the preview's sheet, drawn with boxes: the first page has the
/// title and a chart, even pages a picture, the rest text. Its contents are laid out at full
/// size and scaled, so 50% leaves room around them and 150% runs off the page, as printing
/// would. A slot with no page left on the last sheet stays empty.
#[component]
pub fn MiniPage(dialogs: Dialogs, position: usize, layout: Memo<Sheet>) -> impl IntoView {
    let print = dialogs.print;
    let page = move || {
        let per_sheet = print.per_sheet_count() as usize;
        let at = print.sheet.get() as usize * per_sheet + position;
        print.pages_or_all().get(at).copied()
    };
    let size = move |pick: fn(&Sheet) -> f32| move || Some(format!("{:.1}px", layout.with(pick)));
    let scale = move || Some(format!("scale({:.2})", print.scale.get() / 100.0));
    let kind = move || {
        Some(
            match page() {
                Some(1) => "first",
                Some(n) if n % 2 == 0 => "picture",
                Some(_) => "text",
                None => "none",
            }
            .to_owned(),
        )
    };
    let lines = |count: usize| -> Vec<AnyView> {
        (0..count)
            .map(|i| {
                let short = (i % 5 == 4).then(|| "true".to_owned());
                AnyView::new(view! { box(class = "sd-mini__line", attr:data-short = short) {} })
            })
            .collect()
    };

    view! {
        box(class = "sd-mini-cell") {
            box(
                class = "sd-mini",
                attr:data-kind = kind,
                attr:data-gray = move || print.in_grayscale().then(|| "true".to_owned()),
                style:width = size(|s| s.page_width),
                style:height = size(|s| s.page_height)
            ) {
                column(class = "sd-mini__content", style:transform = scale) {
                    box(class = "sd-mini__title") {}
                    box(class = "sd-mini__chart") {
                        box(class = "sd-mini__bar") {}
                        box(class = "sd-mini__bar") {}
                        box(class = "sd-mini__bar") {}
                        box(class = "sd-mini__bar") {}
                    }
                    {lines(5)}
                    box(class = "sd-mini__picture") {}
                    {lines(9)}
                }
                text(class = "sd-mini__number") {{move || page().map(|n| n.to_string()).unwrap_or_default()}}
            }
        }
    }
}
