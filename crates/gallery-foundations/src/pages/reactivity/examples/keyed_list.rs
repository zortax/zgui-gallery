use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// One row of the list. The id is its identity for as long as it exists.
#[derive(Clone, Debug, PartialEq)]
struct Fruit {
    id: u32,
    name: &'static str,
}

const NAMES: &[&str] = &[
    "Apple",
    "Banana",
    "Cherry",
    "Damson",
    "Elderberry",
    "Fig",
    "Grape",
    "Honeydew",
    "Kiwi",
    "Lemon",
    "Mango",
    "Nectarine",
];

#[component]
pub fn KeyedList() -> impl IntoView {
    install_stylesheet(
        "example-reactivity-keyed-list",
        include_str!("keyed_list.css"),
    );
    let fruits = RwSignal::new(
        (0..5)
            .map(|id| Fruit {
                id,
                name: NAMES[id as usize],
            })
            .collect::<Vec<_>>(),
    );
    let next_id = StoredValue::new(5_u32);

    let add = move |_: &mut EventCx<'_, events::Click>| {
        let id = next_id.get_value();
        next_id.set_value(id + 1);
        fruits.update(|list| {
            list.insert(
                0,
                Fruit {
                    id,
                    name: NAMES[id as usize % NAMES.len()],
                },
            );
        });
    };

    view! {
        column(class = "keyed") {
            row(class = "doc-row") {
                Button(size = ButtonSize::Sm, on:click = add) {
                    Lucide(icon = lucide::PLUS)
                    "Add"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| fruits.update(|list| list.reverse())
                ) {
                    Lucide(icon = lucide::ARROW_UP_DOWN)
                    "Reverse"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| fruits.update(|list| list.rotate_left(1))
                ) {
                    Lucide(icon = lucide::ROTATE_CW)
                    "Rotate"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| fruits.update(|list| list.sort_by_key(|f| f.name))
                ) {
                    Lucide(icon = lucide::ARROW_DOWN_A_Z)
                    "Sort"
                }
            }
            column(class = "keyed__list") {
                // Rows are matched by key, so a moved row keeps its nodes and its own state.
                for fruit in move || fruits.get(), key = |fruit: &Fruit| fruit.id {
                    FruitRow(
                        fruit = fruit,
                        on_remove = UnsyncCallback::new(move |id: u32| {
                            fruits.update(|list| list.retain(|f| f.id != id));
                        })
                    )
                }
            }
        }
    }
}

/// A row with state of its own: the votes survive every reorder because the row is moved, not
/// rebuilt.
#[component]
fn FruitRow(fruit: Fruit, on_remove: UnsyncCallback<u32>) -> impl IntoView {
    let votes = RwSignal::new(0);
    let id = fruit.id;

    view! {
        row(class = "keyed__row") {
            text(class = "keyed__id") {{format!("#{id}")}}
            text(class = "keyed__name") {{fruit.name}}
            spacer()
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                on:click = move |_| votes.update(|v| *v += 1)
            ) {
                Lucide(icon = lucide::THUMBS_UP)
                text {{move || votes.get().to_string()}}
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                a11y:label = "Remove",
                on:click = move |_| on_remove.run(id)
            ) {
                Lucide(icon = lucide::X)
            }
        }
    }
}
