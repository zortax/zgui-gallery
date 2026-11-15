use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Orientation, RovingFocusProps};

/// A titled section of the sidebar that folds away: a heading with a count, and its entries as
/// one tab stop that the arrow keys walk.
///
/// The section opens and closes through `Collapsible`, which measures its entries and animates
/// to that height, so the sections below slide rather than jump.
#[component]
pub fn SideGroup(
    #[prop(into)] title: String,
    #[prop(into, default = Signal::stored_local(String::new()))] count: Signal<
        String,
        LocalStorage,
    >,
    #[prop(default = true)] open: bool,
    #[prop(default = false)] nested: bool,
    #[prop(optional)] icon: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let label = title.clone();

    view! {
        Collapsible(default_open = open, class = "gitc-group", attr:data-nested = nested.then(|| "true".to_owned())) {
            CollapsibleTrigger(class = "gitc-group__head") {
                box(class = "gitc-group__chevron") { Lucide(icon = lucide::CHEVRON_RIGHT) }
                {icon.map(|icon| view! { box(class = "gitc-group__icon") { Lucide(icon = icon) } }.into_view())}
                text(class = "gitc-group__title") {{title}}
                text(class = "gitc-group__count") {{move || count.get()}}
            }
            CollapsibleContent {
                RovingFocus(
                    orientation = Orientation::Vertical,
                    wrap = false,
                    class = "gitc-group__items",
                    a11y:role = {Role::ListBox},
                    a11y:label = label
                ) {
                    {children.into_view_once()}
                }
            }
        }
    }
}
