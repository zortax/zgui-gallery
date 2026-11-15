use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::{LocalStorage, RenderEffect};
use zgui::{component, view};
use zgui_ui::listbox::Listbox;
use zgui_ui::prelude::*;

const CSS: &str = include_str!("tags.css");

const LABELS: [&str; 9] = [
    "bug",
    "documentation",
    "enhancement",
    "good first issue",
    "help wanted",
    "performance",
    "accessibility",
    "question",
    "wontfix",
];

#[component]
pub fn ComboboxTags() -> impl IntoView {
    install_stylesheet("example-combobox-tags", CSS);
    let picked = RwSignal::new_local(vec!["bug".to_owned(), "accessibility".to_owned()]);
    // The combobox never holds a value: each choice is added to the list instead, so the
    // same label can be chosen again after it was removed.
    let add = Binding::controlled(Signal::stored_local(String::new()), move |label: String| {
        if !picked.with(|all| all.contains(&label)) {
            picked.update(|all| all.push(label));
        }
    });

    view! {
        column(class = "tags") {
            row(class = "tags__list") {
                for label in move || picked.get(), key = |label: &String| label.clone() {
                    Badge(variant = BadgeVariant::Secondary, class = "tags__badge") {
                        {label.clone()}
                        Button(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::IconXs,
                            class = "tags__remove",
                            a11y:label = format!("Remove {label}"),
                            on:click = {
                                let label = label.clone();
                                move |_| picked.update(|all| all.retain(|l| *l != label))
                            }
                        ) {
                            Lucide(icon = lucide::X, size = IconSize::Sm)
                        }
                    }
                }
            }
            Combobox(value = add) {
                ComboboxInput(placeholder = "Add a label…", label = "Add a label")
                ComboboxContent {
                    {LABELS
                        .iter()
                        .map(|label| {
                            view! {
                                ComboboxItem(value = *label, text = *label) {
                                    Lucide(icon = lucide::TAG)
                                    text {{*label}}
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                    ComboboxEmpty {"No such label."}
                }
                ClearOnAdd(picked = picked)
            }
        }
    }
}

/// Empties the field each time a label is added, ready for the next one.
#[component]
fn ClearOnAdd(picked: RwSignal<Vec<String>, LocalStorage>) -> impl IntoView {
    if let Some(listbox) = Listbox::current() {
        let clear = RenderEffect::new(move |_| {
            let _ = picked.with(Vec::len);
            listbox.set_filter("");
        });
        on_cleanup_local(move || drop(clear));
    }
}
