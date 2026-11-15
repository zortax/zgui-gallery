use std::collections::BTreeSet;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::{LocalStorage, UnsyncCallback};
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::Faceted;

/// A dashed button that opens a searchable checklist of values to filter by.
///
/// How many values are chosen shows on the button in a badge that is always there, so the
/// button keeps its width as values are picked and the filters beside it stay put.
#[component]
pub fn FacetFilter<T: Faceted>(
    title: &'static str,
    options: &'static [T],
    selected: RwSignal<BTreeSet<T>, LocalStorage>,
    /// How many tasks carry each value.
    count: UnsyncCallback<T, usize>,
) -> impl IntoView {
    let chosen = move || selected.with(BTreeSet::len);
    let empty = Signal::derive_local(move || chosen() == 0);

    view! {
        Popover {
            PopoverTrigger(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "facet"
            ) {
                Lucide(icon = lucide::CIRCLE_PLUS, size = IconSize::Sm)
                text {{title}}
                Badge(
                    variant = BadgeVariant::Secondary,
                    class = "facet__badge",
                    attr:data-empty = move || empty.get().then(|| "true".to_owned())
                ) {{move || chosen().to_string()}}
            }
            PopoverContent(
                placement = Placement::new(Side::Bottom, Align::Start),
                class = "facet__popover"
            ) {
                Command {
                    CommandInput(placeholder = title, label = title)
                    CommandList {
                        CommandGroup {
                            {options
                                .iter()
                                .map(|value| view! {
                                    FacetOption(value = *value, selected = selected, count = count)
                                }.into_view())
                                .collect::<Vec<_>>()}
                        }
                        // Always listed and disabled while nothing is chosen, so the list keeps
                        // its length.
                        CommandSeparator()
                        CommandGroup {
                            CommandItem(
                                value = "clear",
                                text = "Clear filters",
                                disabled = empty,
                                on_select = UnsyncCallback::new(move |()| {
                                    selected.set(BTreeSet::new());
                                }),
                                class = "facet__clear"
                            ) {"Clear filters"}
                        }
                        CommandEmpty {"No results found."}
                    }
                }
            }
        }
    }
}

#[component]
fn FacetOption<T: Faceted>(
    value: T,
    selected: RwSignal<BTreeSet<T>, LocalStorage>,
    count: UnsyncCallback<T, usize>,
) -> impl IntoView {
    let facet = value.facet();
    let checked = move || selected.with(|set| set.contains(&value));
    let toggle = UnsyncCallback::new(move |()| {
        selected.update(|set| {
            if !set.remove(&value) {
                set.insert(value);
            }
        });
    });

    view! {
        CommandItem(value = facet.key, text = facet.label, on_select = toggle) {
            box(
                class = "facet__check",
                attr:data-checked = move || checked().then(|| "true".to_owned())
            ) {
                Lucide(icon = lucide::CHECK, size = IconSize::Sm)
            }
            Lucide(icon = facet.icon, size = IconSize::Sm, class = "facet__icon")
            text(class = "facet__label") {{facet.label}}
            text(class = "facet__count") {{move || count.run(value).to_string()}}
        }
    }
}
