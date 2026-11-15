use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

/// One filter of the sidebar: an icon, a name that ellipsizes, and a live count in a slot of
/// fixed width. The chosen one is filled; nothing about it changes size.
#[component]
pub fn FilterItem(
    icon: &'static str,
    label: &'static str,
    count: Signal<usize, LocalStorage>,
    selected: Signal<bool, LocalStorage>,
    /// Which colour the icon takes, for a status.
    #[prop(optional)]
    tone: Option<&'static str>,
    on_select: UnsyncCallback<()>,
) -> impl IntoView {
    view! {
        control(
            class = "xfer-filter",
            attr:data-selected = move || selected.get().then(|| "true".to_owned()),
            attr:data-tone = tone.map(str::to_owned),
            attr:data-empty = move || (count.get() == 0).then(|| "true".to_owned()),
            tabindex = Focus::Sequential,
            a11y:role = {Role::ListBoxOption},
            a11y:label = label,
            a11y:selected = move || selected.get(),
            on:click = move |_| on_select.run(()),
            on:key_down = move |ev| {
                if matches!(&ev.key, Key::Named(NamedKey::Enter | NamedKey::Space)) {
                    on_select.run(());
                    ev.prevent_default();
                }
            }
        ) {
            box(class = "xfer-filter__icon") { Lucide(icon = icon, size = IconSize::Sm) }
            text(class = "xfer-filter__label") {{label}}
            text(class = "xfer-filter__count") {{move || count.get().to_string()}}
        }
    }
}
