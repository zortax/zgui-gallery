use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

#[component]
pub fn RovingToolbar() -> impl IntoView {
    install_stylesheet("example-a11y-roving", include_str!("roving.css"));
    let align = RwSignal::new("left");

    view! {
        column(class = "roving") {
            // One tab stop for the whole group; the arrow keys, Home and End move inside it.
            // The group's role and name go through `attrs`, onto the element that has the keys.
            RovingFocus(
                orientation = Orientation::Horizontal,
                class = "roving__bar",
                a11y:role = Role::Toolbar,
                a11y:label = "Text alignment"
            ) {
                ToolButton(icon = lucide::TEXT_ALIGN_START, name = "left", align = align)
                ToolButton(icon = lucide::TEXT_ALIGN_CENTER, name = "center", align = align)
                ToolButton(icon = lucide::TEXT_ALIGN_END, name = "right", align = align)
                ToolButton(icon = lucide::TEXT_ALIGN_JUSTIFY, name = "justify", align = align)
            }
            text(
                class = "roving__sample",
                style:text-align = move || Some(align.get().to_owned())
            ) {
                "Tab reaches the toolbar once. The arrow keys move between its buttons, and Tab \
                 leaves it again. Tabbing back returns to the button that was active last."
            }
        }
    }
}

/// One item of the group. It takes its tab index from the group and becomes the active item
/// whenever it receives focus.
#[component]
fn ToolButton(
    icon: &'static str,
    name: &'static str,
    align: RwSignal<&'static str>,
) -> impl IntoView {
    let node = NodeRef::new();
    let item = use_roving_item(node);

    view! {
        control(
            class = "roving__button",
            node_ref = node,
            tabindex = move || item.map_or(Focus::Sequential, |item| item.tabindex().get()),
            a11y:role = Role::RadioButton,
            a11y:label = name,
            a11y:selected = move || align.get() == name,
            state:checked = move || align.get() == name,
            on:focus_in = move |_| {
                if let Some(item) = item {
                    item.activate();
                }
            },
            on:click = move |_| align.set(name)
        ) {
            Lucide(icon = icon)
        }
    }
}
