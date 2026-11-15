use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{CURRENT_PAGE, PAGE_COUNT, PRINTERS};
use super::dialogs::Dialogs;

/// What to print and where: the printer with its status, the copies, and the pages.
///
/// The printer's status and the range's error each have a line of their own that is there
/// from the start, so a printer going offline or a range going wrong moves nothing below.
#[component]
pub fn PrintSettings(dialogs: Dialogs) -> impl IntoView {
    let print = dialogs.print;
    let printer = move || PRINTERS[print.printer_index()];
    let collate = Binding::controlled(
        Signal::derive_local(move || {
            if print.collate.get() {
                Checked::Yes
            } else {
                Checked::No
            }
        }),
        move |checked: Checked| print.collate.set(checked == Checked::Yes),
    );
    let pages = Binding::controlled(
        Signal::derive_local(move || print.pages.get()),
        move |pages: String| print.set_pages(pages),
    );
    let range = Binding::controlled(
        Signal::derive_local(move || print.range.get()),
        move |range: String| print.set_range(range),
    );
    let not_range = Signal::derive_local(move || print.pages.get() != "range");
    let error = move || print.chosen().err();
    let invalid = Signal::derive_local(move || error().is_some());

    view! {
        box(class = "sd-form") {
            label(class = "sd-form__label") {"Printer"}
            column(class = "sd-form__field") {
                Select(value = print.printer) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = "Printer", class = "sd-form__select") {
                        SelectValue()
                    }
                    SelectContent {
                        for index in move || (0..PRINTERS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                            SelectItem(value = index.to_string(), text = PRINTERS[index].name) {
                                box(class = "sd-dot", attr:data-tone = PRINTERS[index].status.tone()) {}
                                text {{PRINTERS[index].name}}
                            }
                        }
                    }
                }
                row(class = "sd-print__status") {
                    box(class = "sd-dot", attr:data-tone = move || Some(printer().status.tone().to_owned())) {}
                    text(class = "sd-print__status-text") {
                        {move || format!("{} · {}", printer().status.label(), printer().location)}
                    }
                }
            }
            label(class = "sd-form__label") {"Copies"}
            row(class = "sd-form__field sd-form__inline") {
                row(class = "sd-stepper", a11y:role = {Role::Group}, a11y:label = "Copies") {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::IconSm,
                        class = "sd-stepper__less",
                        a11y:label = "Fewer copies",
                        disabled = Signal::derive_local(move || print.copies.get() <= 1),
                        on:click = move |_| print.set_copies(print.copies.get_untracked() - 1)
                    ) {
                        Lucide(icon = lucide::MINUS)
                    }
                    text(class = "sd-print__copies-value", a11y:live = zgui::vocab::Live::Polite) {
                        {move || print.copies.get().to_string()}
                    }
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::IconSm,
                        class = "sd-stepper__more",
                        a11y:label = "More copies",
                        disabled = Signal::derive_local(move || print.copies.get() >= 99),
                        on:click = move |_| print.set_copies(print.copies.get_untracked() + 1)
                    ) {
                        Lucide(icon = lucide::PLUS)
                    }
                }
                row(class = "sd-check") {
                    Checkbox(
                        checked = collate,
                        disabled = Signal::derive_local(move || print.copies.get() <= 1),
                        a11y:label = "Collate"
                    )
                    text {"Collate"}
                }
            }
            label(class = "sd-form__label") {"Pages"}
            column(class = "sd-form__field") {
                RadioGroup(value = pages, orientation = zgui_ui_primitives::Orientation::Horizontal, label = "Pages", class = "sd-print__pages") {
                    row(class = "sd-radio") { RadioGroupItem(value = "all", label = "All") text {{format!("All {PAGE_COUNT}")}} }
                    row(class = "sd-radio") { RadioGroupItem(value = "current", label = "Current page") text {{format!("Page {CURRENT_PAGE}")}} }
                    row(class = "sd-radio") { RadioGroupItem(value = "range", label = "Range", class = "sd-print__range-radio") text {"Range"} }
                }
                Input(
                    value = range,
                    disabled = not_range,
                    invalid = invalid,
                    label = "Page range",
                    placeholder = "1-3, 5",
                    class = "sd-print__range"
                )
                text(
                    class = "sd-print__hint",
                    attr:data-shown = move || error().is_some().then(|| "true".to_owned()),
                    a11y:live = zgui::vocab::Live::Polite
                ) {
                    {move || error().unwrap_or_else(|| "Pages print in order, each once".to_owned())}
                }
            }
        }
    }
}
