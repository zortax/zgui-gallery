use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn VirtualListDynamic() -> impl IntoView {
    install_stylesheet("example-virtual-list-dynamic", include_str!("dynamic.css"));
    // Both the count and the row height are signals; the list follows them live.
    let count = RwSignal::new_local(1_000_usize);
    let density = RwSignal::new_local(vec!["comfortable".to_owned()]);
    let row_size = Signal::derive_local(move || {
        if density.get().first().is_some_and(|d| d == "compact") {
            28.0
        } else {
            44.0
        }
    });

    view! {
        column(class = "virtual-dynamic") {
            row(class = "virtual-dynamic__bar") {
                Button(size = ButtonSize::Sm, on:click = move |_| count.update(|n| *n += 10_000)) {
                    "Add 10,000"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| count.set(0)
                ) {"Clear"}
                ToggleGroup(
                    value = density,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Density"
                ) {
                    ToggleGroupItem(value = "compact") {"Compact"}
                    ToggleGroupItem(value = "comfortable") {"Comfortable"}
                }
                text(class = "virtual-dynamic__count") {{move || format!("{} rows", count.get())}}
            }
            if move || count.get() == 0 {
                text(class = "virtual-dynamic__empty") {"No rows. Add some."}
            } else {
                VirtualList(
                    count = count,
                    row_size = row_size,
                    label = "Items",
                    class = "virtual-dynamic__list",
                    row = move |index: usize| view! {
                        row(class = "virtual-dynamic__row") {{format!("Item {}", index + 1)}}
                    }
                )
            }
        }
    }
}
