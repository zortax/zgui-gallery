use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::method::Method;
use super::request::Request;

/// The method, in its colour. The trigger has a fixed width, sized for OPTIONS, so a longer
/// method never pushes the URL along.
#[component]
pub fn MethodSelect(request: Request) -> impl IntoView {
    let method = request.method;
    let value = Binding::controlled(
        Signal::derive_local(move || method.get().as_str().to_owned()),
        move |chosen: String| {
            if let Some(m) = Method::parse(&chosen) {
                method.set(m);
            }
        },
    );

    view! {
        Select(value = value) {
            SelectTrigger(label = "Method", class = "apic-method") {
                text(class = "apic-method__name", attr:data-method = move || Some(method.get().tone())) {
                    {move || method.get().as_str()}
                }
            }
            SelectContent(class = "apic-method__list") {
                MethodItems()
            }
        }
    }
}

/// The methods, each in its colour. Built inside the list, which is rebuilt each time it opens.
#[component]
fn MethodItems() -> impl IntoView {
    Method::ALL
        .iter()
        .map(|m| {
            view! {
                SelectItem(value = m.as_str(), class = "apic-method__item") {
                    text(class = "apic-method__name", attr:data-method = m.tone()) {{m.as_str()}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
