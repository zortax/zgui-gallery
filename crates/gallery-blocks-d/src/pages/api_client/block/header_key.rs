use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::listbox::Listbox;
use zgui_ui::prelude::*;

use super::data::HEADER_NAMES;
use super::kv::{Field, KvList};

/// A header name, completed from the common ones. A name that is not on the list is taken as
/// typed, through an option that offers exactly the text in the field.
#[component]
pub fn HeaderKey(list: KvList, id: u32, placeholder: &'static str) -> impl IntoView {
    let key = Signal::derive_local(move || list.row(id).map(|r| r.pair.key).unwrap_or_default());
    let value = Binding::controlled(key, move |name: String| {
        list.write(id, Field::Key, name);
    });

    view! {
        Combobox(value = value) {
            ComboboxInput(placeholder = placeholder, label = "Header name", class = "apic-kv__input apic-kv__key")
            ComboboxContent(class = "apic-kv__names") {
                HeaderNames()
                TypedName()
            }
            KnownAs(key = key)
        }
    }
}

/// The common names.
#[component]
fn HeaderNames() -> impl IntoView {
    HEADER_NAMES
        .iter()
        .map(|name| view! { ComboboxItem(value = *name) {{*name}} }.into_view())
        .collect::<Vec<_>>()
}

/// "Use X-Trace-Id": the text typed, when it is not one of the common names.
#[component]
fn TypedName() -> impl IntoView {
    let listbox = Listbox::current();
    let typed = move || {
        listbox
            .map(|l| l.filter().trim().to_owned())
            .filter(|t| !t.is_empty() && !HEADER_NAMES.iter().any(|n| n.eq_ignore_ascii_case(t)))
    };
    view! {
        {move || typed().map(|name| view! {
            ComboboxItem(value = name.clone(), text = name.clone(), class = "apic-kv__typed") {
                text(class = "apic-kv__typed-name") {{format!("Use “{name}”")}}
            }
        }.into_view())}
    }
}

/// Tells the field what a name that is not an option reads as: itself.
#[component]
fn KnownAs(key: Signal<String, LocalStorage>) -> impl IntoView {
    if let Some(listbox) = Listbox::current() {
        let learn = RenderEffect::new(move |_| {
            let name = key.get();
            if !name.is_empty() {
                listbox.remember(&name, &name);
            }
        });
        on_cleanup_local(move || drop(learn));
    }
}
