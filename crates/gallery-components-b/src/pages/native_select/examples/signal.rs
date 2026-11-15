use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("signal.css");

const PRODUCTS: [(&str, u32, f32); 5] = [
    ("Mechanical keyboard", 129, 4.7),
    ("USB-C dock", 89, 4.2),
    ("Monitor arm", 59, 4.5),
    ("Desk mat", 25, 4.8),
    ("Webcam", 74, 3.9),
];

#[component]
pub fn NativeSelectSignal() -> impl IntoView {
    install_stylesheet("example-native-select-signal", CSS);
    // The select writes `sort` and the list below reads it.
    let sort = RwSignal::new_local(String::from("rating"));
    let sorted = move || {
        let mut items = PRODUCTS.to_vec();
        match sort.get().as_str() {
            "price-asc" => items.sort_by_key(|item| item.1),
            "price-desc" => items.sort_by_key(|item| std::cmp::Reverse(item.1)),
            "name" => items.sort_by_key(|item| item.0),
            _ => items.sort_by(|a, b| b.2.total_cmp(&a.2)),
        }
        items
    };

    view! {
        column(class = "shop") {
            row(class = "shop__bar") {
                text(class = "shop__count") {"5 products"}
                NativeSelect(value = sort, size = NativeSelectSize::Sm, a11y:label = "Sort by") {
                    NativeSelectOption(value = "rating") {"Top rated"}
                    NativeSelectOption(value = "price-asc") {"Price: low to high"}
                    NativeSelectOption(value = "price-desc") {"Price: high to low"}
                    NativeSelectOption(value = "name") {"Name"}
                }
            }
            for item in move || sorted(), key = |item: &(&str, u32, f32)| item.0 {
                row(class = "shop__item") {
                    text {{item.0}}
                    text(class = "shop__meta") {{format!("★ {:.1}", item.2)}}
                    text(class = "shop__price") {{format!("${}", item.1)}}
                }
            }
        }
    }
}
