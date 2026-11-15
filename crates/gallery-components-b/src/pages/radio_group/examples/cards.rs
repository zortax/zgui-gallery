use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui::radio_group::RadioContext;
use zgui_ui_primitives::Orientation;

const CSS: &str = include_str!("cards.css");

#[component]
pub fn RadioGroupCards() -> impl IntoView {
    install_stylesheet("example-radio-group-cards", CSS);
    let speed = RwSignal::new_local(String::from("standard"));
    let total = move || match speed.get().as_str() {
        "express" => 54.99 + 9.00,
        "overnight" => 54.99 + 19.00,
        _ => 54.99,
    };

    view! {
        column(class = "shipping-speed") {
            RadioGroup(
                value = speed,
                orientation = Orientation::Horizontal,
                label = "Shipping speed",
                class = "shipping-speed__options"
            ) {
                SpeedCard(
                    value = "standard",
                    icon = lucide::PACKAGE,
                    title = "Standard",
                    detail = "4–6 working days",
                    price = "Free"
                )
                SpeedCard(
                    value = "express",
                    icon = lucide::TRUCK,
                    title = "Express",
                    detail = "2 working days",
                    price = "$9.00"
                )
                SpeedCard(
                    value = "overnight",
                    icon = lucide::PLANE,
                    title = "Overnight",
                    detail = "Order by 4 pm",
                    price = "$19.00"
                )
            }
            row(class = "shipping-speed__total") {
                text {"Order total"}
                text(class = "shipping-speed__amount") {{move || format!("${:.2}", total())}}
            }
        }
    }
}

/// A radio drawn as a card. Pressing anywhere on the card chooses it.
#[component]
fn SpeedCard(
    value: &'static str,
    icon: &'static str,
    title: &'static str,
    detail: &'static str,
    price: &'static str,
) -> impl IntoView {
    let group = RadioContext::current();
    let chosen = move || group.is_some_and(|group| group.is_chosen(value));

    view! {
        column(
            class = "speed-card",
            attr:data-chosen = move || chosen().then(|| "true".to_owned()),
            on:click = move |_| {
                if let Some(group) = group {
                    group.choose(value);
                }
            }
        ) {
            row(class = "speed-card__top") {
                Lucide(icon = icon)
                RadioGroupItem(value = value, label = title)
            }
            text(class = "speed-card__title") {{title}}
            text(class = "speed-card__detail") {{detail}}
            text(class = "speed-card__price") {{price}}
        }
    }
}
