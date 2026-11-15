use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{MARGINS, PAPERS};
use super::dialogs::Dialogs;
use super::mini_page::MiniPageProps;
use super::sheet_layout::{Sheet, sheet};

/// The preview: one sheet as the settings print it, in an area of fixed size.
///
/// The area never moves or resizes. Inside it the sheet turns with the orientation, takes the
/// paper's proportions, and its margins and page grid follow the settings; those boxes
/// transition, so a change reads as the sheet itself changing. The arrows walk the sheets.
#[component]
pub fn PrintPreview(dialogs: Dialogs) -> impl IntoView {
    let print = dialogs.print;
    let layout = Memo::new(move |_| {
        let paper = PAPERS[print
            .paper
            .with(|p| p.parse::<usize>().unwrap_or(0))
            .min(PAPERS.len() - 1)];
        let margin = MARGINS[print
            .margins
            .with(|m| m.parse::<usize>().unwrap_or(0))
            .min(MARGINS.len() - 1)]
        .1;
        sheet(
            paper,
            print.landscape.get(),
            margin,
            print.per_sheet_count(),
        )
    });
    let px = |value: f32| Some(format!("{value:.1}px"));
    let get = move |pick: fn(&Sheet) -> f32| move || px(layout.with(pick));
    let grid = move || {
        let s = layout.get();
        Some(format!("repeat({}, minmax(0, 1fr))", s.columns))
    };
    let grid_rows = move || Some(format!("repeat({}, minmax(0, 1fr))", layout.get().rows));
    let slots = move || (0..print.per_sheet_count() as usize).collect::<Vec<_>>();
    let two_sided = move || print.sides.with(|s| s != "off");
    let label = move || {
        let (side, sides) = (print.sheet.get(), print.sides_count());
        if two_sided() {
            let face = if side % 2 == 0 { "front" } else { "back" };
            format!("Sheet {} of {}, {face}", side / 2 + 1, print.paper_count())
        } else {
            format!("Sheet {} of {sides}", side + 1)
        }
    };
    let summary = move || {
        let copies = print.copies.get();
        let pages = count(print.pages_or_all().len() as u32, "page", "pages");
        let sheets = count(print.paper_count() * copies, "sheet", "sheets");
        format!(
            "{pages} · {} · {sheets} of paper",
            count(copies, "copy", "copies")
        )
    };

    view! {
        column(class = "sd-print__preview") {
            box(class = "sd-print__area", a11y:role = {Role::Image}, a11y:label = move || label()) {
                box(
                    class = "sd-print__paper",
                    style:width = get(|s| s.width),
                    style:height = get(|s| s.height),
                    style:padding = get(|s| s.margin)
                ) {
                    box(
                        class = "sd-print__grid",
                        style:grid-template-columns = grid,
                        style:grid-template-rows = grid_rows
                    ) {
                        for position in move || slots(), key = |p: &usize| *p {
                            MiniPage(dialogs = dialogs, position = position, layout = layout)
                        }
                    }
                }
            }
            row(class = "sd-print__nav") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Previous sheet",
                    disabled = Signal::derive_local(move || print.sheet.get() == 0),
                    on:click = move |_| print.step_sheet(-1)
                ) {
                    Lucide(icon = lucide::CHEVRON_LEFT)
                }
                text(class = "sd-print__sheet") {{label}}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Next sheet",
                    disabled = Signal::derive_local(move || print.sheet.get() + 1 >= print.sides_count()),
                    on:click = move |_| print.step_sheet(1)
                ) {
                    Lucide(icon = lucide::CHEVRON_RIGHT)
                }
            }
            text(class = "sd-print__summary") {{summary}}
        }
    }
}

/// A count and its noun: `1 copy`, `2 copies`.
fn count(n: u32, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
