use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CATEGORIES: &[&str] = &["Design", "Engineering", "Marketing", "Sales", "Support"];

#[component]
pub fn SheetFilters() -> impl IntoView {
    install_stylesheet("example-sheet", include_str!("sheet.css"));
    install_stylesheet("example-sheet-filters", include_str!("filters.css"));
    let remote = RwSignal::new_local(true);
    let chosen = RwSignal::new_local(vec!["Engineering"]);

    view! {
        Sheet {
            SheetTrigger(variant = ButtonVariant::Outline, class = "sheet-filters-trigger") {
                Lucide(icon = lucide::SLIDERS_HORIZONTAL)
                text {{move || format!("Filters ({})", chosen.with(Vec::len))}}
            }
            // A form that has to be applied or reset: the scrim does not close it and there is
            // no corner cross. Escape still does.
            SheetContent(
                class = "sheet-wide",
                dismiss_on_outside_press = false,
                dismiss_control = false
            ) {
                SheetHeader {
                    SheetTitle {"Filter openings"}
                    SheetDescription {"Narrow the list of 128 open positions."}
                }
                FilterForm(remote = remote, chosen = chosen)
                SheetFooter(class = "sheet-footer-row") {
                    Button(variant = ButtonVariant::Ghost, on:click = move |_| {
                        chosen.set(Vec::new());
                        remote.set(false);
                    }) {
                        "Reset"
                    }
                    SheetClose(variant = ButtonVariant::Default) {"Show results"}
                }
            }
        }
    }
}

#[component]
fn FilterForm(
    remote: RwSignal<bool, LocalStorage>,
    chosen: RwSignal<Vec<&'static str>, LocalStorage>,
) -> impl IntoView {
    let boxes = CATEGORIES
        .iter()
        .map(|category| {
            let category = *category;
            let checked = Binding::controlled(
                Signal::derive_local(move || {
                    if chosen.with(|list| list.contains(&category)) {
                        Checked::Yes
                    } else {
                        Checked::No
                    }
                }),
                move |next: Checked| {
                    chosen.update(|list| {
                        list.retain(|item| *item != category);
                        if next == Checked::Yes {
                            list.push(category);
                        }
                    });
                },
            );
            view! {
                Field(orientation = FieldOrientation::Horizontal) {
                    Checkbox(checked = checked, a11y:label = category)
                    FieldLabel {{category}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "sheet-body") {
            FieldSet {
                FieldLegend(variant = FieldLegendVariant::Label) {"Department"}
                box(class = "sheet-filters__grid") {{boxes}}
            }
            Separator()
            Field(orientation = FieldOrientation::Horizontal) {
                FieldContent {
                    FieldLabel {"Remote only"}
                    FieldDescription {"Hide roles that need you in an office."}
                }
                Switch(checked = remote, a11y:label = "Remote only")
            }
        }
    }
}
