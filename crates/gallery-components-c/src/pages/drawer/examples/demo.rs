use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Calories burned on each of the last thirteen days.
const HISTORY: &[u32] = &[
    400, 300, 200, 300, 200, 278, 189, 239, 300, 200, 278, 189, 349,
];

#[component]
pub fn DrawerDemo() -> impl IntoView {
    install_stylesheet("example-drawer-goal", include_str!("demo.css"));
    let goal = RwSignal::new_local(350_u32);

    view! {
        Drawer {
            DrawerTrigger(variant = ButtonVariant::Outline, class = "drawer-demo-trigger") {
                "Open Drawer"
            }
            DrawerContent {
                column(class = "drawer-goal") {
                    DrawerHeader {
                        DrawerTitle {"Move goal"}
                        DrawerDescription {"Set your daily activity goal."}
                    }
                    GoalPicker(goal = goal)
                    DrawerFooter {
                        DrawerClose(variant = ButtonVariant::Default) {"Submit"}
                        DrawerClose(variant = ButtonVariant::Outline) {"Cancel"}
                    }
                }
            }
        }
    }
}

#[component]
fn GoalPicker(goal: RwSignal<u32, LocalStorage>) -> impl IntoView {
    let bars = HISTORY
        .iter()
        .map(|calories| {
            let height = Some(format!("{}%", calories * 100 / 400));
            view! { box(class = "drawer-goal__bar", style:height = height) }.into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "drawer-goal__body") {
            row(class = "drawer-goal__picker") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    class = "drawer-goal__step",
                    a11y:label = "Decrease",
                    disabled = Signal::derive_local(move || goal.get() <= 200),
                    on:click = move |_| goal.update(|goal| *goal = goal.saturating_sub(10))
                ) {
                    Lucide(icon = lucide::MINUS)
                }
                column(class = "drawer-goal__value") {
                    text(class = "drawer-goal__number") {{move || goal.get().to_string()}}
                    text(class = "drawer-goal__unit") {"CALORIES/DAY"}
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    class = "drawer-goal__step",
                    a11y:label = "Increase",
                    disabled = Signal::derive_local(move || goal.get() >= 400),
                    on:click = move |_| goal.update(|goal| *goal += 10)
                ) {
                    Lucide(icon = lucide::PLUS)
                }
            }
            row(class = "drawer-goal__chart", a11y:hidden = true) {{bars}}
        }
    }
}
