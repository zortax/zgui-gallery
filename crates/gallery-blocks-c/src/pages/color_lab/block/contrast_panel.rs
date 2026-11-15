use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::background_menu::BackgroundMenuProps;
use super::color::contrast;
use super::contrast_badge::ContrastBadgeProps;
use super::lab::Lab;
use super::tool_button::ToolButtonProps;

/// The WCAG contrast of the colour as text on a background: a sample, the ratio with a verdict
/// in the heading, and pass or fail for normal and large text at AA and AAA.
#[component]
pub fn ContrastPanel(lab: Lab) -> impl IntoView {
    // A translucent text colour is measured as it shows: laid over the background.
    let ratio = Memo::new(move |_| {
        let background = lab.background.get().rgb();
        let text = lab.paint.get();
        contrast(text.rgb().over(text.alpha, background), background)
    });
    let at_least = move |needed: f64| Signal::derive_local(move || ratio.get() >= needed);
    let verdict = move || match ratio.get() {
        r if r >= 7.0 => "Passes AAA",
        r if r >= 4.5 => "Passes AA",
        r if r >= 3.0 => "Large text only",
        _ => "Not readable",
    };
    let text_hex = move || lab.paint.get().to_hex();

    view! {
        column(class = "lab-section lab-contrast") {
            row(class = "lab-contrast__head") {
                text(class = "lab-section__title") {"Contrast"}
                text(class = "lab-contrast__verdict") {{move || verdict()}}
            }
            // Two rows, label and well, with the swap between them on the right.
            box(class = "lab-contrast__wells") {
                text(class = "lab-well__label") {"Text"}
                row(class = "lab-well") {
                    box(
                        class = "lab-well__chip",
                        style:background-color = move || Some(lab.paint.get().css())
                    )
                    text(class = "lab-well__value") {{move || text_hex()}}
                }
                box(class = "lab-contrast__swap") {
                    ToolButton(
                        icon = lucide::ARROW_UP_DOWN,
                        label = "Swap text and background",
                        on:click = move |_| lab.swap_contrast()
                    )
                }
                text(class = "lab-well__label") {"Background"}
                BackgroundMenu(lab = lab)
            }
            column(
                class = "lab-contrast__sample",
                style:background-color = move || Some(lab.background.get().css()),
                style:color = move || Some(lab.paint.get().css())
            ) {
                text(class = "lab-contrast__large") {"Harbor at dusk"}
                text(class = "lab-contrast__normal") {"Ferries leave pier 4 every 20 minutes."}
                // The same pair the other way round, as a filled button would use it.
                row(class = "lab-contrast__actions") {
                    text(
                        class = "lab-contrast__pill",
                        style:background-color = move || Some(lab.paint.get().css()),
                        style:color = move || Some(lab.background.get().css())
                    ) {"Book a ferry"}
                    text(class = "lab-contrast__pill lab-contrast__pill--outline") {"Timetable"}
                }
            }
            // The ratio heads the column of text sizes, beside the two levels.
            box(class = "lab-contrast__grid") {
                text(class = "lab-contrast__ratio") {{move || format!("{:.2}:1", ratio.get())}}
                text(class = "lab-contrast__level") {"AA"}
                text(class = "lab-contrast__level") {"AAA"}
                text(class = "lab-contrast__kind") {"Normal text"}
                ContrastBadge(level = "AA normal text", pass = at_least(4.5))
                ContrastBadge(level = "AAA normal text", pass = at_least(7.0))
                text(class = "lab-contrast__kind") {"Large text"}
                ContrastBadge(level = "AA large text", pass = at_least(3.0))
                ContrastBadge(level = "AAA large text", pass = at_least(4.5))
            }
        }
    }
}
