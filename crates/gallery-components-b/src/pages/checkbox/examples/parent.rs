use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("parent.css");

const TOPPINGS: [&str; 4] = ["Mozzarella", "Basil", "Mushrooms", "Olives"];

#[component]
pub fn CheckboxParent() -> impl IntoView {
    install_stylesheet("example-checkbox-parent", CSS);
    let picked = RwSignal::new_local([true, true, false, false]);

    // The parent's state is computed from the children, so it is Mixed when some are ticked.
    // Pressing it ticks every child, or clears them all when all were ticked.
    let all = Binding::controlled(
        Signal::derive_local(move || {
            let ticked = picked.with(|p| p.iter().filter(|t| **t).count());
            match ticked {
                0 => Checked::No,
                n if n == TOPPINGS.len() => Checked::Yes,
                _ => Checked::Mixed,
            }
        }),
        move |next: Checked| picked.set([next.is_checked(); 4]),
    );

    view! {
        column(class = "toppings") {
            row(class = "toppings__row toppings__row--all") {
                Checkbox(checked = all, a11y:label = "All toppings")
                text {"All toppings"}
            }
            column(class = "toppings__children") {
                {TOPPINGS
                    .iter()
                    .enumerate()
                    .map(|(index, name)| {
                        let one = Binding::controlled(
                            Signal::derive_local(move || Checked::from(picked.with(|p| p[index]))),
                            move |next: Checked| picked.update(|p| p[index] = next.is_checked()),
                        );
                        view! {
                            row(class = "toppings__row") {
                                Checkbox(checked = one, a11y:label = *name)
                                text {{*name}}
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
        }
    }
}
