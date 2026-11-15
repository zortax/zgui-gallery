use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("removable.css");

const FILTERS: [&str; 4] = ["status: open", "label: bug", "author: mei", "sort: updated"];

#[component]
pub fn BadgeRemovable() -> impl IntoView {
    install_stylesheet("example-badge-removable", CSS);
    let filters = RwSignal::new_local(FILTERS.map(str::to_owned).to_vec());
    let reset = move |_: &mut EventCx<'_, events::Click>| {
        filters.set(FILTERS.map(str::to_owned).to_vec());
    };

    view! {
        row(class = "doc-row") {
            for filter in move || filters.get(), key = |filter: &String| filter.clone() {
                Badge(variant = BadgeVariant::Secondary, class = "chip") {
                    {filter.clone()}
                    control(
                        class = "chip__remove",
                        tabindex = Focus::Sequential,
                        a11y:role = {Role::Button},
                        a11y:label = format!("Remove filter {filter}"),
                        on:click = {
                            let filter = filter.clone();
                            move |_| filters.update(|all| all.retain(|f| *f != filter))
                        }
                    ) {
                        Lucide(icon = lucide::X, size = IconSize::Sm)
                    }
                }
            }
            if move || filters.with(Vec::is_empty) {
                text(class = "chip-empty") {"No filters applied."}
            } else {}
            Button(variant = ButtonVariant::Link, size = ButtonSize::Xs, on:click = reset) {
                "Reset"
            }
        }
    }
}
